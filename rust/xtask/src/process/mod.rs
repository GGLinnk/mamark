//! External programs, behind a seam a test can replace.

mod command_runner;
mod completed;
mod constants;
mod error;
mod failure_output;
mod interruption;
mod invocation;
#[cfg(test)]
mod scripted_runner;
mod system_runner;
mod termination;

pub use command_runner::{CommandRunner, checked_output};
pub use completed::Completed;
pub use error::{InterruptionError, ProcessError};
pub use failure_output::FailureOutput;
pub use interruption::Interruption;
pub use invocation::{Invocation, Streams};
#[cfg(test)]
pub use scripted_runner::ScriptedRunner;
pub use system_runner::SystemRunner;
pub use termination::Termination;
