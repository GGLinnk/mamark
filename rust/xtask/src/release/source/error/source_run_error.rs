use std::path::PathBuf;

use crate::filesystem::FilesystemError;

/// A source run description that cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum SourceRunError {
    #[error("{} does not describe a source run", path.display())]
    Invalid {
        path: PathBuf,
        #[source]
        source: serde_json::Error,
    },
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
