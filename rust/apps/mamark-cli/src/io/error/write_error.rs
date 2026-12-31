/// Why the PNG cannot be written.
#[derive(Debug, thiserror::Error)]
pub enum WriteError {
    #[error("Output must have a .png extension")]
    NotPngExtension,
    #[error("Output already exists")]
    AlreadyExists,
    #[error("Cannot create the output file")]
    Create(#[source] std::io::Error),
    #[error("Cannot write PNG to stdout")]
    StandardOutput(#[source] std::io::Error),
    #[error("Cannot finish writing PNG")]
    FlushStandardOutput(#[source] std::io::Error),
    #[error("Cannot complete export; the new output may be incomplete")]
    Incomplete(#[source] std::io::Error),
}
