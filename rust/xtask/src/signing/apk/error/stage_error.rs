use std::path::PathBuf;

use super::ApkError;
use crate::filesystem::FilesystemError;
use crate::signing::keystore::{KeystoreError, PinError};

/// Failure to verify the APKs and stage them.
#[derive(Debug, thiserror::Error)]
pub enum StageError {
    #[error("Keystore certificate does not match the pin")]
    PinMismatch,
    #[error("unreadable Android configuration {}", path.display())]
    Config {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error("No APKs were produced")]
    NoApk,
    #[error("An APK must be a file: {}", path.display())]
    NotAFile { path: PathBuf },
    #[error("Both ARM64 and x86_64 APK support are required")]
    MissingArchitecture,
    #[error("cannot encode the signing manifest")]
    Encode(#[source] serde_json::Error),
    #[error(transparent)]
    Pin(#[from] PinError),
    #[error(transparent)]
    Keystore(#[from] KeystoreError),
    #[error(transparent)]
    Apk(#[from] ApkError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
