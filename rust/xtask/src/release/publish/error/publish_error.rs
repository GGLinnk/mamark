use std::path::PathBuf;

use super::CollectError;
use crate::release::SequenceField;
use crate::{
    environment::EnvironmentError, filesystem::FilesystemError, github::IdentifierError,
    process::ProcessError,
};

/// Failure to publish a release.
#[derive(Debug, thiserror::Error)]
pub enum PublishError {
    #[error("Release input belongs to another repository")]
    OtherRepository,
    #[error("The release input selects no distribution")]
    EmptySelection,
    #[error("The release input selects a distribution twice")]
    DoubledSelection,
    #[error("Downloaded distributions do not match the approved build")]
    SelectionMismatch,
    #[error("A downloaded distribution is empty: {}", path.display())]
    EmptyDistribution { path: PathBuf },
    #[error("A downloaded distribution is not a directory: {}", path.display())]
    NotADistribution { path: PathBuf },
    #[error("A downloaded distribution is a symbolic link: {}", path.display())]
    LinkedDistribution { path: PathBuf },
    #[error("Invalid release sequence: the {field} is not a number")]
    Sequence { field: SequenceField },
    #[error(transparent)]
    Identifier(#[from] IdentifierError),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    #[error(transparent)]
    Collect(#[from] CollectError),
    #[error(transparent)]
    Process(#[from] ProcessError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
