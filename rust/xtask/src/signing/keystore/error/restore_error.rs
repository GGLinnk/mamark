use super::{KeystoreError, PinError};
use crate::{environment::EnvironmentError, filesystem::FilesystemError};

/// Failure to restore the pinned keystore.
#[derive(Debug, thiserror::Error)]
pub enum RestoreError {
    #[error("Missing persistent signing secret; refusing ephemeral signing")]
    MissingSecret,
    #[error("Oversized persistent signing secret; refusing ephemeral signing")]
    OversizedSecret,
    #[error("Signing secret is not valid Base64")]
    NotBase64,
    #[error("Invalid keystore size: {bytes} bytes")]
    Size { bytes: u64 },
    #[error("Signing certificate differs from the pinned identity")]
    PinMismatch,
    #[error("Refusing to overwrite a different local debug keystore")]
    DifferentKeystore,
    #[error(transparent)]
    Pin(#[from] PinError),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    #[error(transparent)]
    Keystore(#[from] KeystoreError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
