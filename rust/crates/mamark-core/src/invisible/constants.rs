//! The v1 encoding.
//! A change to these values can leave existing marks unreadable.

/// Side of a carrier block, in pixels.
pub(crate) const BLOCK_SIDE: u32 = 8;
/// Pixels of a carrier block.
pub(super) const BLOCK_PIXELS: usize = (BLOCK_SIDE * BLOCK_SIDE) as usize;
/// Smallest number of complete blocks that takes a mark, so that each payload bit is repeated.
pub(crate) const MINIMUM_CARRIER_BLOCKS: u64 = 768;
/// Secret-bound bits carried by a mark.
pub(super) const PAYLOAD_BITS: usize = 128;
/// Bytes of the keyed tag that hold the payload bits.
pub(super) const TAG_BYTES: usize = PAYLOAD_BITS / u8::BITS as usize;
/// DCT frequency pairs `(u, v)` that each block carries one bit on.
pub(super) const CARRIER_FREQUENCIES: [(u32, u32); 2] = [(2, 3), (3, 2)];
/// Distance between two quantization levels of a coefficient, in luminance units.
pub(super) const QUANTIZATION_STEP: f32 = 34.0;
/// Period of the bit values along the quantization levels: neighbouring levels carry opposite bits.
pub(super) const QUANTIZATION_PARITY: i8 = 2;
/// ITU-R BT.601 weights of red, green and blue in the luminance.
pub(super) const LUMINANCE_WEIGHTS: [f32; 3] = [0.299, 0.587, 0.114];
/// Normalization of an orthonormal 8 x 8 DCT-II basis whose two frequencies are above zero.
pub(super) const DCT_SCALE: f32 = 0.25;
/// Divisor of the DCT-II angle: twice the block side.
pub(super) const DCT_ANGLE_DIVISOR: f32 = 16.0;
/// Domain separating the keyed tag of an identity.
pub(super) const IDENTITY_DOMAIN: &[u8] = b"mamark/identity/v1\0";
/// Domain separating the seed of the carrier assignment.
pub(super) const BLOCK_SEED_DOMAIN: &[u8] = b"mamark/blocks/v1";
/// Payload bits the majority votes must rebuild for a detection.
pub(super) const MINIMUM_MATCHING_BITS: usize = 124;
/// Share of carriers that must agree for a detection, which refuses weak majorities.
pub(super) const MINIMUM_CARRIER_AGREEMENT: f32 = 0.60;
