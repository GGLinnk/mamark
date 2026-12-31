use crate::filesystem::FilesystemError;

/// Failure to write the synthetic image.
#[derive(Debug, thiserror::Error)]
pub enum FixtureError {
    #[error("cannot encode the image")]
    Encode(#[from] png::EncodingError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
