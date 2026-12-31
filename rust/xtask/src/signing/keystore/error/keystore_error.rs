use std::{io, path::PathBuf};

use crate::process::ProcessError;

/// A keystore whose certificate cannot be trusted or read.
#[derive(Debug, thiserror::Error)]
pub enum KeystoreError {
    #[error("Keystore does not exist: {}", path.display())]
    Missing { path: PathBuf },
    #[error("Keystore must not be a symbolic link: {}", path.display())]
    SymbolicLink { path: PathBuf },
    #[error("Keystore must be a regular file: {}", path.display())]
    NotRegularFile { path: PathBuf },
    #[error("cannot inspect the keystore {}", path.display())]
    Inspect {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("Invalid keystore size: {bytes} bytes")]
    Size { bytes: u64 },
    #[error("Keystore must contain the signing private key, not just its public certificate")]
    NoPrivateKey,
    #[error(transparent)]
    Process(#[from] ProcessError),
}
