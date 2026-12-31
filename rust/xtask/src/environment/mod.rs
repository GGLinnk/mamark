//! Environment variables of the tools that run `xtask`, read through one replaceable owner.

mod constants;
mod error;
mod process_environment;
mod variables;

pub use constants::{
    COMMIT, REPOSITORY, RUN_ATTEMPT, RUN_ID, RUN_NUMBER, STEP_OUTPUT, STEP_SUMMARY, WORKFLOW,
};
pub use error::EnvironmentError;
pub use process_environment::ProcessEnvironment;
pub use variables::Environment;
