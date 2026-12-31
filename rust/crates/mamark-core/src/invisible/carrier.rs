use super::constants::{BLOCK_SEED_DOMAIN, BLOCK_SIDE, CARRIER_FREQUENCIES, PAYLOAD_BITS};
use crate::SecretKey;
use crate::constants::SHA256_BYTES;
use sha2::{Digest, Sha256};

/// One frequency of one block, carrying one payload bit.
pub(super) struct Carrier {
    pub(super) block_x: u32,
    pub(super) block_y: u32,
    /// Index into `CARRIER_FREQUENCIES`.
    pub(super) frequency: usize,
    /// Index of the payload bit.
    pub(super) bit: usize,
    /// Value XORed with the bit before it is written.
    pub(super) flip: u8,
}

/// Carriers of an image of these dimensions, block rows first, assigned from the key.
pub(super) fn carriers(dimensions: (u32, u32), key: &SecretKey) -> impl Iterator<Item = Carrier> {
    let seed = Sha256::digest([BLOCK_SEED_DOMAIN, key.expose().as_bytes()].concat());
    let (width, height) = dimensions;
    let (columns, rows) = (width / BLOCK_SIDE, height / BLOCK_SIDE);
    (0..rows)
        .flat_map(move |block_y| (0..columns).map(move |block_x| (block_x, block_y)))
        .zip(0_u64..)
        .flat_map(move |((block_x, block_y), block_index)| {
            (0..CARRIER_FREQUENCIES.len()).map(move |frequency| {
                let mut hasher = Sha256::new();
                hasher.update(seed);
                hasher.update(block_index.to_le_bytes());
                hasher.update([frequency as u8]);
                let [low, high, flip, ..]: [u8; SHA256_BYTES] = hasher.finalize().into();
                Carrier {
                    block_x,
                    block_y,
                    frequency,
                    bit: usize::from(u16::from_le_bytes([low, high])) % PAYLOAD_BITS,
                    flip: flip & 1,
                }
            })
        })
}
