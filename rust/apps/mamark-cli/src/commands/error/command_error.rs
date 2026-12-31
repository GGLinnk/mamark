use super::RefusedSetting;
use crate::io::{ReadError, WriteError};
use mamark_core::{EngineError, OptionsError};

/// Why a command stopped.
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error("The image and font cannot both be read from stdin")]
    BothFromStandardInput,
    #[error(transparent)]
    Read(#[from] ReadError),
    #[error(transparent)]
    Write(#[from] WriteError),
    #[error(transparent)]
    Options(#[from] RefusedSetting),
    #[error(transparent)]
    Engine(EngineError),
    #[error("Cannot write the report")]
    Report(#[source] serde_json::Error),
}

impl From<OptionsError> for CommandError {
    fn from(error: OptionsError) -> Self {
        Self::Options(RefusedSetting(error))
    }
}

impl From<EngineError> for CommandError {
    /// A setting the engine refuses is told as one refused before it is called.
    fn from(error: EngineError) -> Self {
        match error {
            EngineError::Options(refused) => refused.into(),
            other @ (EngineError::Codec(_) | EngineError::Font(_) | EngineError::Preview(_)) => {
                Self::Engine(other)
            }
        }
    }
}
