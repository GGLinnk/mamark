/// A certificate fingerprint that cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum FingerprintError {
    #[error("Expected a certificate fingerprint of {expected} hexadecimal digits, found {found}")]
    Length {
        expected: usize,
        found: usize,
        #[source]
        source: hex::FromHexError,
    },
    #[error("A certificate fingerprint holds hexadecimal digits and colons only")]
    NotHexadecimal(#[source] hex::FromHexError),
}
