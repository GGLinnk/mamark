use std::path::PathBuf;

use super::KeystoreError;
use crate::{filesystem::FilesystemError, process::ProcessError};

/// Failure to create or reuse the preview key.
#[derive(Debug, thiserror::Error)]
pub enum InitializeError {
    #[error("Keep the private signing key outside the source checkout: {}", checkout.display())]
    InsideCheckout { checkout: PathBuf },
    #[error(transparent)]
    Keystore(#[from] KeystoreError),
    #[error(transparent)]
    Process(#[from] ProcessError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
