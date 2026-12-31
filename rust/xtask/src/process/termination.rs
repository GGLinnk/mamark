use std::{fmt, process::ExitStatus};

/// How a program ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Termination {
    /// It returned an exit code.
    Exit(i32),
    /// A signal ended it.
    Signal,
}

impl From<ExitStatus> for Termination {
    fn from(status: ExitStatus) -> Self {
        status.code().map_or(Self::Signal, Self::Exit)
    }
}

impl fmt::Display for Termination {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Exit(code) => write!(formatter, "exit code {code}"),
            Self::Signal => formatter.write_str("termination by a signal"),
        }
    }
}
