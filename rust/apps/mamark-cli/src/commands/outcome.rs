use super::constants::NOT_DETECTED_STATUS;
use std::process::ExitCode;

/// How a command that ran to its end finished.
pub enum Outcome {
    Completed,
    NotDetected,
}

impl From<Outcome> for ExitCode {
    fn from(outcome: Outcome) -> Self {
        match outcome {
            Outcome::Completed => Self::SUCCESS,
            Outcome::NotDetected => Self::from(NOT_DETECTED_STATUS),
        }
    }
}
