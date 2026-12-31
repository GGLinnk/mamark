use crate::digest::FingerprintError;

/// A signature report without exactly one readable signer.
#[derive(Debug, thiserror::Error)]
pub enum SignerError {
    #[error("Expected exactly one APK signing certificate, found {found}")]
    Count { found: usize },
    #[error("the signer digest is incomplete")]
    Fingerprint(#[from] FingerprintError),
}
