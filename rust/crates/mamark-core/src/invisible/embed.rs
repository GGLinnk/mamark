use super::carrier::carriers;
use super::constants::{QUANTIZATION_PARITY, QUANTIZATION_STEP};
use super::dct_basis::DctBasis;
use super::keyed_tag::KeyedTag;
use crate::{Label, SecretKey};
use image::RgbaImage;

pub(crate) fn embed(image: &mut RgbaImage, label: &Label, key: &SecretKey) {
    let tag = KeyedTag::new(label, key);
    let bases = DctBasis::of_carriers();
    let parity = f32::from(QUANTIZATION_PARITY);
    for carrier in carriers(image.dimensions(), key) {
        let basis = &bases[carrier.frequency];
        let desired = f32::from(tag.bit(carrier.bit) ^ carrier.flip);
        let current = basis.coefficient(image, carrier.block_x, carrier.block_y);
        // Nearest quantization level whose parity is the desired bit.
        let nearest = (((current / QUANTIZATION_STEP - desired) / parity).round() * parity
            + desired)
            * QUANTIZATION_STEP;
        basis.add(image, carrier.block_x, carrier.block_y, nearest - current);
    }
}
