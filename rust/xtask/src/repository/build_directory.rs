use std::path::{Path, PathBuf};

use serde::Deserialize;

use super::{
    BuildDirectoryError,
    constants::{CARGO, CARGO_VARIABLE},
    layout::manifest,
};
use crate::{
    environment::{Environment, EnvironmentError},
    process::{CommandRunner, FailureOutput, Invocation, checked_output},
};

/// The part of `cargo metadata` the tool reads.
#[derive(Deserialize)]
struct Metadata {
    target_directory: PathBuf,
}

/// The Cargo that started the tool, or the one found on `PATH`.
///
/// # Errors
///
/// The variable naming it is not valid Unicode.
fn cargo(environment: &dyn Environment) -> Result<String, EnvironmentError> {
    Ok(environment.optional(CARGO_VARIABLE)?.unwrap_or_else(|| CARGO.to_owned()))
}

/// Folder Cargo builds a checkout into.
///
/// `CARGO_TARGET_DIR` and the `target-dir` of a Cargo configuration move it away from `target`.
///
/// # Errors
///
/// Cargo cannot be run, or does not answer with the folder.
pub fn build_directory(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    root: &Path,
) -> Result<PathBuf, BuildDirectoryError> {
    let query = Invocation::new(cargo(environment)?)
        .arguments(["metadata", "--format-version", "1", "--no-deps", "--manifest-path"])
        .argument(manifest(root));
    let answer = checked_output(runner, &query, FailureOutput::Reported)?;
    let metadata: Metadata =
        serde_json::from_slice(&answer).map_err(BuildDirectoryError::Metadata)?;
    Ok(metadata.target_directory)
}
