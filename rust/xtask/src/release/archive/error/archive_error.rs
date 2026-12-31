use std::{io, path::PathBuf};

use super::RecordedTimeError;
use crate::filesystem::FilesystemError;
use crate::release::AssetError;

/// Failure to write a download archive.
#[derive(Debug, thiserror::Error)]
pub enum ArchiveError {
    #[error("Archive already exists: {}", path.display())]
    AlreadyExists { path: PathBuf },
    #[error("cannot archive {}", path.display())]
    Entry {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot start the ZIP member of {}", path.display())]
    ZipEntry {
        path: PathBuf,
        #[source]
        source: zip::result::ZipError,
    },
    #[error("ZIP cannot record the modification time of {}", path.display())]
    Timestamp {
        path: PathBuf,
        #[source]
        source: RecordedTimeError,
    },
    #[error("cannot complete the tar archive")]
    Finish(#[source] io::Error),
    #[error("cannot complete the ZIP archive")]
    FinishZip(#[source] zip::result::ZipError),
    #[error(transparent)]
    Asset(#[from] AssetError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
