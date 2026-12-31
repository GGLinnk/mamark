use crate::FailureCode;
use serde::Serialize;

/// A failure as an adapter answers it to a caller that reads typed values.
///
/// The caller tells causes apart by the number or the name, never by the message.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Failure {
    /// Number of the cause.
    pub code: i32,
    /// Name of the cause.
    pub name: &'static str,
    /// What happened, in English, without the label, the key or a path.
    pub message: String,
}

impl Failure {
    /// The failure of a cause, described by its message.
    pub fn new(code: impl FailureCode, message: impl Into<String>) -> Self {
        Self { code: code.number(), name: code.name(), message: message.into() }
    }
}
