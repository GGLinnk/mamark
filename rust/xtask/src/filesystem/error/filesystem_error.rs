use std::{io, path::PathBuf};

/// Failure of a file operation.
#[derive(Debug, thiserror::Error)]
pub enum FilesystemError {
    #[error("cannot read {}", path.display())]
    Read {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot write {}", path.display())]
    Write {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot create {}", path.display())]
    Create {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{} already exists and is never replaced", path.display())]
    AlreadyExists { path: PathBuf },
    #[error("cannot remove {}", path.display())]
    Remove {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot create the directory {}", path.display())]
    CreateDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot create a temporary directory")]
    CreateTemporaryDirectory {
        #[source]
        source: io::Error,
    },
    #[error("cannot remove the temporary directory {}", path.display())]
    RemoveTemporaryDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot remove the temporary directory {} after a failure: {removal}", path.display())]
    RemoveTemporaryDirectoryAfterFailure {
        path: PathBuf,
        removal: io::Error,
        #[source]
        work: Box<dyn std::error::Error + Send + Sync>,
    },
    #[error("cannot inspect {}", path.display())]
    Inspect {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot resolve {}", path.display())]
    Resolve {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("{} leads through too many symbolic links", path.display())]
    LinkChain { path: PathBuf },
    #[error("cannot list the directory {}", path.display())]
    ReadDirectory {
        path: PathBuf,
        #[source]
        source: io::Error,
    },
    #[error("cannot walk the directory {}", path.display())]
    Walk {
        path: PathBuf,
        #[source]
        source: walkdir::Error,
    },
    #[error("the home directory of the current user is unknown")]
    UnknownHome,
    #[error("{} names another user's home; give the full path", path.display())]
    OtherUserHome { path: PathBuf },
}
