use std::num::ParseIntError;

use super::VersionCodeError;
use crate::{environment::EnvironmentError, filesystem::FilesystemError};

/// Failure to write the Android version override.
#[derive(Debug, thiserror::Error)]
pub enum ConfigureError {
    #[error("environment variable {name} is not a non-negative integer")]
    NotANumber {
        name: &'static str,
        #[source]
        source: ParseIntError,
    },
    #[error("cannot encode the configuration override")]
    Encode(#[source] serde_json::Error),
    #[error(transparent)]
    VersionCode(#[from] VersionCodeError),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
