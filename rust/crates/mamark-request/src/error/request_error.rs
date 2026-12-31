use crate::{ErrorCode, Failure};
use mamark_core::{EngineError, OptionsError};
use serde_json::error::Category;

/// Why the request of an adapter was refused or failed.
#[derive(Debug, thiserror::Error)]
pub enum RequestError {
    /// The JSON is longer than a request carries.
    #[error("the options have {bytes} bytes, more than the {maximum} allowed")]
    OptionsTooLarge {
        /// Size of the JSON.
        bytes: usize,
        /// Longest accepted JSON.
        maximum: usize,
    },
    /// The options are not a JSON document.
    ///
    /// The parser's message can quote the request, which holds the label and the key.
    /// Only the kind and the place of the fault are kept.
    #[error("the options are not valid JSON at line {line}, column {column}")]
    OptionsNotJson {
        /// Kind of fault the parser met.
        category: Category,
        /// Line of the fault, from 1.
        line: usize,
        /// Column of the fault.
        column: usize,
    },
    /// The options are JSON of another shape than the request.
    ///
    /// The parser's message can quote the request, so only the place of the fault is kept.
    #[error("the options do not describe the request at line {line}, column {column}")]
    OptionsMismatch {
        /// Line of the fault, from 1.
        line: usize,
        /// Column of the fault.
        column: usize,
    },
    /// A value of the request is refused.
    #[error(transparent)]
    Refused(#[from] OptionsError),
    /// The engine refused or failed the request.
    #[error(transparent)]
    Engine(#[from] EngineError),
}

impl RequestError {
    pub(crate) fn unreadable(error: &serde_json::Error) -> Self {
        let (line, column) = (error.line(), error.column());
        match error.classify() {
            Category::Data => Self::OptionsMismatch { line, column },
            category @ (Category::Syntax | Category::Eof | Category::Io) => {
                Self::OptionsNotJson { category, line, column }
            }
        }
    }

    /// This failure as an adapter answers it, the message followed by its causes.
    pub fn failure(&self) -> Failure {
        let message = match self {
            Self::Engine(error) => error.message_with_causes(),
            Self::OptionsTooLarge { .. }
            | Self::OptionsNotJson { .. }
            | Self::OptionsMismatch { .. }
            | Self::Refused(_) => self.to_string(),
        };
        Failure::new(self.code(), message)
    }

    /// The stable number of this cause.
    pub fn code(&self) -> ErrorCode {
        match self {
            Self::OptionsTooLarge { .. } => ErrorCode::OptionsTooLarge,
            Self::OptionsNotJson { .. } | Self::OptionsMismatch { .. } => {
                ErrorCode::UnreadableOptions
            }
            Self::Refused(error) => ErrorCode::from(error),
            Self::Engine(error) => ErrorCode::from(error),
        }
    }
}
