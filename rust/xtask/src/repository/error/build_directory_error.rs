use crate::{environment::EnvironmentError, process::ProcessError};

/// Failure to learn where Cargo builds a checkout.
#[derive(Debug, thiserror::Error)]
pub enum BuildDirectoryError {
    #[error("cargo metadata did not name a build folder")]
    Metadata(#[source] serde_json::Error),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    #[error(transparent)]
    Process(#[from] ProcessError),
}
