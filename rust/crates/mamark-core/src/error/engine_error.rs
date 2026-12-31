use crate::{CodecError, FontError, OptionsError, PreviewError};
use std::error::Error;

/// Why an engine operation was refused or failed.
///
/// No variant carries source bytes, a label or a secret.
#[derive(Debug, thiserror::Error)]
pub enum EngineError {
    /// A setting is refused.
    #[error(transparent)]
    Options(#[from] OptionsError),
    /// The image is refused, or cannot be read or written.
    #[error(transparent)]
    Codec(#[from] CodecError),
    /// The local font cannot be used.
    #[error(transparent)]
    Font(#[from] FontError),
    /// The interactive session cannot serve the request.
    #[error(transparent)]
    Preview(#[from] PreviewError),
}

impl EngineError {
    /// The message followed by the message of each underlying cause, for a text-only boundary.
    pub fn message_with_causes(&self) -> String {
        let mut message = self.to_string();
        let mut cause = self.source();
        while let Some(source) = cause {
            message = format!("{message}: {source}");
            cause = source.source();
        }
        message
    }
}
