use super::{SelectionError, ValidationError};
use crate::{github::IdentifierError, process::ProcessError};

/// Failure to resolve an approved build.
#[derive(Debug, thiserror::Error)]
pub enum ResolveError {
    #[error("Enter the numeric ID of a validation run")]
    RunId,
    #[error("gh returned something other than JSON for {endpoint}")]
    Response {
        endpoint: String,
        #[source]
        source: serde_json::Error,
    },
    #[error("gh returned an unexpected answer for {endpoint}")]
    UnexpectedResponse { endpoint: String },
    #[error(transparent)]
    Repository(#[from] IdentifierError),
    #[error(transparent)]
    Process(#[from] ProcessError),
    #[error(transparent)]
    Validation(#[from] ValidationError),
    #[error(transparent)]
    Selection(#[from] SelectionError),
}
