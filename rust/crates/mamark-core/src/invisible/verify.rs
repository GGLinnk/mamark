use super::Verification;
use super::carrier::carriers;
use super::constants::{
    MINIMUM_CARRIER_AGREEMENT, MINIMUM_MATCHING_BITS, PAYLOAD_BITS, QUANTIZATION_PARITY,
    QUANTIZATION_STEP,
};
use super::dct_basis::DctBasis;
use super::keyed_tag::KeyedTag;
use crate::{Label, SecretKey};
use image::RgbaImage;

pub(crate) fn verify(image: &RgbaImage, label: &Label, key: &SecretKey) -> Verification {
    let tag = KeyedTag::new(label, key);
    let bases = DctBasis::of_carriers();
    let mut votes = [0_i32; PAYLOAD_BITS];
    let mut agreeing = 0_usize;
    let mut carrier_count = 0_usize;
    for carrier in carriers(image.dimensions(), key) {
        let basis = &bases[carrier.frequency];
        let coefficient = basis.coefficient(image, carrier.block_x, carrier.block_y);
        let level = (coefficient / QUANTIZATION_STEP).round() as i32;
        let decoded = (level.rem_euclid(i32::from(QUANTIZATION_PARITY)) as u8) ^ carrier.flip;
        votes[carrier.bit] += if decoded == 1 { 1 } else { -1 };
        if decoded == tag.bit(carrier.bit) {
            agreeing += 1;
        }
        carrier_count += 1;
    }
    let matching_bits =
        votes.iter().enumerate().filter(|&(bit, &vote)| u8::from(vote > 0) == tag.bit(bit)).count();
    let agreement = agreeing as f32 / carrier_count as f32;
    // Bit votes alone would accept an image with few or weak samples.
    Verification {
        detected: matching_bits >= MINIMUM_MATCHING_BITS && agreement >= MINIMUM_CARRIER_AGREEMENT,
        matching_bits,
        total_bits: PAYLOAD_BITS,
        matching_carriers: agreement,
        carriers: carrier_count,
    }
}

#[cfg(test)]
mod tests {
    use super::super::carrier::Carrier;
    use super::super::embed::embed;
    use super::*;
    use image::Rgba;

    // A degraded v1 mark that is detected stays detected.
    // These cases sit on both sides of each threshold.
    // The thresholds are stated here as numbers, so that moving one turns a case red.

    /// 768 blocks, the fewest that take a mark, each with two carriers.
    const SIZE: (u32, u32) = (256, 192);
    const CARRIERS: usize = 1536;

    /// The report on a v1 mark where the carriers `damaged` selects hold the opposite bit.
    fn degraded(damaged: impl FnOnce(&[Carrier]) -> Vec<bool>) -> Verification {
        let label = Label::new("SYNTHETIC DEGRADED COPY").unwrap();
        let key = SecretKey::new("synthetic-threshold-secret-0123456789").unwrap();
        let mut image = RgbaImage::from_pixel(SIZE.0, SIZE.1, Rgba([128, 128, 128, 255]));
        embed(&mut image, &label, &key);
        let all: Vec<Carrier> = carriers(image.dimensions(), &key).collect();
        let bases = DctBasis::of_carriers();
        for (carrier, damage) in all.iter().zip(damaged(&all)) {
            if damage {
                // One level further, the parity and so the bit are the opposite ones.
                let basis = &bases[carrier.frequency];
                basis.add(&mut image, carrier.block_x, carrier.block_y, QUANTIZATION_STEP);
            }
        }
        verify(&image, &label, &key)
    }

    /// Every carrier of the first `bits` payload bits.
    fn all_of_bits(bits: usize) -> impl FnOnce(&[Carrier]) -> Vec<bool> {
        move |carriers| carriers.iter().map(|carrier| carrier.bit < bits).collect()
    }

    /// All but `agreeing` carriers, each payload bit keeping its majority.
    fn all_but(agreeing: usize) -> impl FnOnce(&[Carrier]) -> Vec<bool> {
        move |carriers| {
            let mut of_bit = [0_usize; PAYLOAD_BITS];
            for carrier in carriers {
                of_bit[carrier.bit] += 1;
            }
            let majority = of_bit.map(|count| count / 2 + 1);
            let mut spare = agreeing - majority.iter().sum::<usize>();
            let mut kept = [0_usize; PAYLOAD_BITS];
            carriers
                .iter()
                .map(|carrier| {
                    if kept[carrier.bit] < majority[carrier.bit] {
                        kept[carrier.bit] += 1;
                    } else if spare > 0 {
                        spare -= 1;
                    } else {
                        return true;
                    }
                    false
                })
                .collect()
        }
    }

    #[test]
    fn a_mark_is_detected_down_to_124_of_its_128_bits() {
        for (wrong, matching, detected) in [(4, 124, true), (5, 123, false)] {
            let report = degraded(all_of_bits(wrong));
            assert_eq!(report.matching_bits, matching, "{report:?}");
            assert!(report.matching_carriers > 0.9, "{report:?}");
            assert_eq!(report.detected, detected, "{report:?}");
        }
    }

    #[test]
    fn a_mark_is_detected_down_to_three_agreeing_carriers_in_five() {
        // 921.6 carriers of 1536 are three in five.
        for (agreeing, detected) in [(922, true), (921, false)] {
            let report = degraded(all_but(agreeing));
            assert_eq!(report.matching_bits, 128, "{report:?}");
            assert_eq!(report.matching_carriers, agreeing as f32 / CARRIERS as f32, "{report:?}");
            assert_eq!(report.detected, detected, "{report:?}");
        }
    }
}
