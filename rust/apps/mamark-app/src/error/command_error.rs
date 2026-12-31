use crate::transport::TransportError;
use mamark_core::{EngineError, OptionsError};
use mamark_request::{ApplicationErrorCode, Failure, RequestError};

/// Why a command failed.
///
/// The interface receives its [`Failure`].
#[derive(Debug, thiserror::Error)]
pub enum CommandError {
    #[error(transparent)]
    Transport(#[from] TransportError),
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("Image processing task failed")]
    ProcessingTask(#[source] tauri::Error),
    #[error("Verification task failed")]
    VerificationTask(#[source] tauri::Error),
    #[error("Preview preparation failed")]
    PreparationTask(#[source] tauri::Error),
    #[error("Preview rendering failed")]
    RenderingTask(#[source] tauri::Error),
    #[error("Preview cleanup failed")]
    CleanupTask(#[source] tauri::Error),
    #[error("Export task failed")]
    ExportTask(#[source] tauri::Error),
    #[error("Preview state unavailable")]
    StateUnavailable,
    #[error("Preview session limit reached")]
    SessionLimit,
    #[error("Preview session expired")]
    SessionExpired,
    #[error("Cannot open the selected destination")]
    OpenDestination(#[source] std::io::Error),
    #[error("Cannot save the PNG")]
    Save(#[source] std::io::Error),
    #[error("Cannot finish saving the PNG")]
    FinishSave(#[source] std::io::Error),
}

impl CommandError {
    /// Whether the application itself failed, rather than the request or the system.
    pub fn is_internal(&self) -> bool {
        match self {
            Self::ProcessingTask(_)
            | Self::VerificationTask(_)
            | Self::PreparationTask(_)
            | Self::RenderingTask(_)
            | Self::CleanupTask(_)
            | Self::ExportTask(_)
            | Self::StateUnavailable
            | Self::SessionLimit => true,
            Self::Transport(_)
            | Self::Request(_)
            | Self::SessionExpired
            | Self::OpenDestination(_)
            | Self::Save(_)
            | Self::FinishSave(_) => false,
        }
    }

    /// What the interface receives of this failure: no path and no value of the request.
    pub fn failure(&self) -> Failure {
        let code = match self {
            Self::Transport(error) => return error.failure(),
            Self::Request(error) => return error.failure(),
            Self::ProcessingTask(_) => ApplicationErrorCode::ProcessingTask,
            Self::VerificationTask(_) => ApplicationErrorCode::VerificationTask,
            Self::PreparationTask(_) => ApplicationErrorCode::PreparationTask,
            Self::RenderingTask(_) => ApplicationErrorCode::RenderingTask,
            Self::CleanupTask(_) => ApplicationErrorCode::CleanupTask,
            Self::ExportTask(_) => ApplicationErrorCode::ExportTask,
            Self::StateUnavailable => ApplicationErrorCode::PreviewStateUnavailable,
            Self::SessionLimit => ApplicationErrorCode::PreviewSessionLimit,
            Self::SessionExpired => ApplicationErrorCode::PreviewSessionExpired,
            Self::OpenDestination(_) => ApplicationErrorCode::OpenDestination,
            Self::Save(_) => ApplicationErrorCode::SaveDestination,
            Self::FinishSave(_) => ApplicationErrorCode::FinishSave,
        };
        Failure::new(code, self.to_string())
    }

    /// What a log may say of this failure: its name in the interface, then sizes and system kinds.
    ///
    /// No value of the request is part of it.
    pub fn diagnosis(&self) -> String {
        match self {
            Self::Transport(error) => error.diagnosis(),
            // The kind only: the text of a system error can name the destination.
            Self::OpenDestination(error) | Self::Save(error) | Self::FinishSave(error) => {
                format!("{}: {:?}", self.failure().name, error.kind())
            }
            Self::Request(_)
            | Self::ProcessingTask(_)
            | Self::VerificationTask(_)
            | Self::PreparationTask(_)
            | Self::RenderingTask(_)
            | Self::CleanupTask(_)
            | Self::ExportTask(_)
            | Self::StateUnavailable
            | Self::SessionLimit
            | Self::SessionExpired => self.failure().name.to_owned(),
        }
    }
}

impl From<OptionsError> for CommandError {
    fn from(error: OptionsError) -> Self {
        Self::Request(RequestError::Refused(error))
    }
}

impl From<EngineError> for CommandError {
    fn from(error: EngineError) -> Self {
        Self::Request(RequestError::Engine(error))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamark_request::FailureCode;

    #[test]
    fn a_log_names_each_cause_as_the_interface_does() {
        let system = || std::io::Error::other("synthetic");
        let failures = [
            CommandError::StateUnavailable,
            CommandError::SessionLimit,
            CommandError::SessionExpired,
            CommandError::OpenDestination(system()),
            CommandError::Save(system()),
            CommandError::FinishSave(system()),
            CommandError::from(OptionsError::BlankLabel),
            TransportError::Magic.into(),
            TransportError::HeaderTooShort { bytes: 2 }.into(),
            TransportError::BodyTooLarge { bytes: 2, maximum: 1 }.into(),
            TransportError::Truncated { bytes: 2 }.into(),
            TransportError::Version { version: 9 }.into(),
            TransportError::NotPng.into(),
            TransportError::LimitOverflow.into(),
            TransportError::Request(RequestError::OptionsTooLarge { bytes: 2, maximum: 1 }).into(),
            TransportError::Request(RequestError::OptionsMismatch { line: 1, column: 2 }).into(),
        ];
        for error in failures {
            let (log, name) = (error.diagnosis(), error.failure().name);
            assert!(log.starts_with(name), "{name}: {log}");
        }
    }

    #[test]
    fn a_system_failure_answers_its_cause_without_the_destination() {
        let system = std::io::Error::other("C:/synthetic/private/destination.png");
        let failure = CommandError::Save(system).failure();
        assert_eq!(failure.name, ApplicationErrorCode::SaveDestination.name());
        assert!(!failure.message.contains("destination.png"), "{failure:?}");
    }
}
