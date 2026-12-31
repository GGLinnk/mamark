//! Redundant keyed frequency watermark (QIM on orthogonal 8x8 DCT coefficients).
//! Not a signature of the underlying ID and not guaranteed to survive geometric edits.

mod carrier;
mod constants;
mod dct_basis;
mod embed;
mod keyed_tag;
mod verification;
mod verify;

pub(crate) use constants::{BLOCK_SIDE, MINIMUM_CARRIER_BLOCKS};
pub(crate) use embed::embed;
pub use verification::Verification;
pub(crate) use verify::verify;
