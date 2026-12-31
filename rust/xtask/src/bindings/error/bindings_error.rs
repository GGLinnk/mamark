use std::path::PathBuf;

use crate::filesystem::FilesystemError;

/// Generated files that are missing, different or cannot be written.
#[derive(Debug, thiserror::Error)]
pub enum BindingsError {
    #[error(
        "{} does not state the Rust constants; run `cargo xtask bindings --root <checkout>`",
        path.display()
    )]
    Stale { path: PathBuf },
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
