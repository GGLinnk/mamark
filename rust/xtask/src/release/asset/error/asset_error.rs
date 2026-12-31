use std::path::PathBuf;

use crate::filesystem::FilesystemError;

/// A file that cannot enter a distribution.
#[derive(Debug, thiserror::Error)]
pub enum AssetError {
    #[error("Required distribution file is missing: {}", path.display())]
    Missing { path: PathBuf },
    #[error("A distribution file is expected: {}", path.display())]
    NotAFile { path: PathBuf },
    #[error("Duplicate release asset: {}", path.display())]
    Duplicate { path: PathBuf },
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
