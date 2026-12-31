use super::constants::{IDENTITY_DOMAIN, TAG_BYTES};
use crate::{Label, SecretKey};
use hmac::{Hmac, Mac};
use sha2::Sha256;

/// Secret-bound bits of an identity, taken from the start of its HMAC-SHA-256.
pub(super) struct KeyedTag([u8; TAG_BYTES]);

impl KeyedTag {
    pub(super) fn new(label: &Label, key: &SecretKey) -> Self {
        let mut hmac = Hmac::<Sha256>::new_from_slice(key.expose().as_bytes())
            .expect("HMAC accepts a key of any length");
        hmac.update(IDENTITY_DOMAIN);
        hmac.update(label.as_str().as_bytes());
        let mut tag = [0_u8; TAG_BYTES];
        tag.copy_from_slice(&hmac.finalize().into_bytes()[..TAG_BYTES]);
        Self(tag)
    }

    /// Bit at `index`, counted from the least significant bit of the first byte.
    pub(super) fn bit(&self, index: usize) -> u8 {
        let byte_bits = u8::BITS as usize;
        (self.0[index / byte_bits] >> (index % byte_bits)) & 1
    }
}
