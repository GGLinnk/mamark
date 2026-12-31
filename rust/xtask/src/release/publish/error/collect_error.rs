use std::path::PathBuf;

use crate::release::AssetError;
use crate::{filesystem::FilesystemError, github::IdentifierError};

/// Failure to gather the files of a release.
#[derive(Debug, thiserror::Error)]
pub enum CollectError {
    #[error("Invalid build provenance: the source commit is malformed")]
    Commit(#[from] IdentifierError),
    #[error("Invalid build provenance: the workflow run ID is not a number")]
    RunId,
    #[error("Invalid build provenance: the workflow run ID is too large")]
    RunIdOutOfRange(#[source] std::num::ParseIntError),
    #[error("Release staging directory must be empty")]
    OutputNotEmpty,
    #[error("A distribution artifact must be a directory: {}", path.display())]
    ArtifactNotADirectory { path: PathBuf },
    #[error("A distribution artifact must not be a symbolic link: {}", path.display())]
    ArtifactLink { path: PathBuf },
    #[error("Release artifacts must contain flat distribution files: {}", path.display())]
    NotFlat { path: PathBuf },
    #[error("A distribution file must not be a symbolic link: {}", path.display())]
    AssetLink { path: PathBuf },
    #[error("Unsafe release asset name: {name}")]
    UnsafeName { name: String },
    #[error("Private key material must never be published: {name}")]
    PrivateKey { name: String },
    #[error("No distributable assets; refusing an empty release")]
    NoAssets,
    #[error("cannot encode the release manifest")]
    Encode(#[source] serde_json::Error),
    #[error(transparent)]
    Asset(#[from] AssetError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
