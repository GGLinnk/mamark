use std::io;

use crate::process::Termination;

/// Failure of an external program call.
#[derive(Debug, thiserror::Error)]
pub enum ProcessError {
    #[error("Required tool not found: {tool}")]
    NotFound { tool: String },
    #[error("Interrupted while running {tool}")]
    Interrupted { tool: String },
    #[error("Interrupted before running {tool}")]
    InterruptedBeforeStart { tool: String },
    #[error("{tool} could not be started")]
    Start {
        tool: String,
        #[source]
        source: io::Error,
    },
    #[error("{tool} did not receive its input")]
    Input {
        tool: String,
        #[source]
        source: io::Error,
    },
    #[error("the end of {tool} could not be awaited")]
    Wait {
        tool: String,
        #[source]
        source: io::Error,
    },
    #[error("the output of {tool} could not be read")]
    Output {
        tool: String,
        #[source]
        source: io::Error,
    },
    #[error("Interrupted, but {tool} could not be ended and still runs")]
    StillRunning {
        tool: String,
        #[source]
        source: io::Error,
    },
    #[error("{tool} failed with {termination}")]
    Failed { tool: String, termination: Termination },
    #[error("{tool} failed with {termination}: {output}")]
    FailedWithOutput { tool: String, termination: Termination, output: String },
}
