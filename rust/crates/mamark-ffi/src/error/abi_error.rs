use crate::error::InputPart;
use mamark_core::EngineError;
use mamark_request::{ErrorCode, RequestError};

/// Why a call of the C ABI failed.
///
/// Its `Display` text is the message of version 1 of the ABI.
#[derive(Debug, thiserror::Error)]
pub(crate) enum AbiError {
    #[error("Input exceeds size limit")]
    InputTooLarge { part: InputPart, bytes: usize, maximum: usize },
    #[error("Nonempty input has a null pointer")]
    NullInput { part: InputPart },
    #[error("{}", request_message(.0))]
    Request(#[from] RequestError),
    #[error("Cannot encode result")]
    UnwritableResult(#[source] serde_json::Error),
}

impl AbiError {
    /// The stable number of this cause.
    pub(crate) fn code(&self) -> ErrorCode {
        match self {
            Self::InputTooLarge { part: InputPart::Image, .. } => ErrorCode::ImageTooLarge,
            Self::InputTooLarge { part: InputPart::Options, .. } => ErrorCode::OptionsTooLarge,
            Self::InputTooLarge { part: InputPart::Font, .. } => ErrorCode::FontTooLarge,
            Self::NullInput { .. } => ErrorCode::NullInput,
            Self::Request(error) => error.code(),
            Self::UnwritableResult(_) => ErrorCode::UnwritableResult,
        }
    }
}

impl From<EngineError> for AbiError {
    fn from(error: EngineError) -> Self {
        Self::Request(RequestError::Engine(error))
    }
}

fn request_message(error: &RequestError) -> String {
    match error {
        RequestError::OptionsTooLarge { .. } => "Input exceeds size limit".to_owned(),
        // Version 1 of the ABI has one message for the options it cannot read.
        RequestError::OptionsNotJson { .. } | RequestError::OptionsMismatch { .. } => {
            "Invalid options".to_owned()
        }
        RequestError::Refused(error) => error.to_string(),
        RequestError::Engine(error) => error.message_with_causes(),
    }
}
