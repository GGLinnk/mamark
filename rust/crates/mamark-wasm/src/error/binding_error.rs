use mamark_core::{EngineError, OptionsError};
use mamark_request::{ErrorCode, Failure, RequestError};
use wasm_bindgen::JsValue;

/// Why a function of the package failed.
///
/// A function throws its [`Failure`], an object with the fields `code`, `name` and `message`.
#[derive(Debug, thiserror::Error)]
pub(crate) enum BindingError {
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("Cannot encode verification result")]
    UnwritableResult(#[source] serde_json::Error),
}

impl BindingError {
    /// What the function throws for this cause.
    pub(crate) fn failure(&self) -> Failure {
        match self {
            Self::Request(error) => error.failure(),
            Self::UnwritableResult(_) => {
                Failure::new(ErrorCode::UnwritableResult, self.to_string())
            }
        }
    }
}

impl From<EngineError> for BindingError {
    fn from(error: EngineError) -> Self {
        Self::Request(RequestError::Engine(error))
    }
}

impl From<OptionsError> for BindingError {
    fn from(error: OptionsError) -> Self {
        Self::Request(RequestError::Refused(error))
    }
}

impl From<BindingError> for JsValue {
    fn from(error: BindingError) -> Self {
        let failure = error.failure();
        serde_wasm_bindgen::to_value(&failure).unwrap_or_else(|unconverted| {
            Self::from_str(&format!("{} ({unconverted})", failure.message))
        })
    }
}
