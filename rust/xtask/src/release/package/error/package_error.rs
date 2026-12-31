use crate::filesystem::FilesystemError;
use crate::{
    environment::EnvironmentError,
    release::{ArchiveError, AssetError},
    repository::BuildDirectoryError,
};

/// Failure to stage a distribution.
#[derive(Debug, thiserror::Error)]
pub enum PackageError {
    #[error("Staging must not be inside a directory being archived")]
    OutputInsideArchivedTree,
    #[error(
        "The frontend is not the web build: it lacks {missing}, which a native build leaves out"
    )]
    NotAWebBuild { missing: &'static str },
    #[error("No {suffix} installer was produced")]
    NoInstaller { suffix: &'static str },
    #[error("Expected one macOS application bundle, found {found}")]
    MacApplicationCount { found: usize },
    #[error("Expected one iOS simulator application bundle, found {found}")]
    IosApplicationCount { found: usize },
    #[error(transparent)]
    BuildDirectory(#[from] BuildDirectoryError),
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
    #[error(transparent)]
    Asset(#[from] AssetError),
    #[error(transparent)]
    Archive(#[from] ArchiveError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
