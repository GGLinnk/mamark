use crate::{environment::EnvironmentError, filesystem::FilesystemError};

/// Failure to hand an approved build to the following steps.
#[derive(Debug, thiserror::Error)]
pub enum RecordError {
    #[error("cannot encode the source run")]
    Encode(#[source] serde_json::Error),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
