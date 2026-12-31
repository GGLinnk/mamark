use crate::{digest::FingerprintError, environment::EnvironmentError};

/// A certificate pin that cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum PinError {
    #[error("the certificate pin is invalid")]
    Fingerprint(#[from] FingerprintError),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
}
