use super::{Completed, FailureOutput, Invocation, ProcessError};

/// Runs external programs.
pub trait CommandRunner {
    /// Run the program to its end, whatever its exit status.
    ///
    /// # Errors
    ///
    /// The program cannot be found, started or communicated with.
    fn run(&self, invocation: &Invocation<'_>) -> Result<Completed, ProcessError>;
}

/// Standard output of a program that must succeed.
///
/// # Errors
///
/// The program cannot run or exits unsuccessfully.
pub fn checked_output(
    runner: &dyn CommandRunner,
    invocation: &Invocation<'_>,
    failure_output: FailureOutput,
) -> Result<Vec<u8>, ProcessError> {
    let completed = runner.run(invocation)?;
    if completed.succeeded() {
        return Ok(completed.stdout);
    }
    let (tool, termination) = (invocation.tool(), completed.termination);
    Err(match failure_output {
        FailureOutput::Withheld => ProcessError::Failed { tool, termination },
        FailureOutput::Reported => ProcessError::FailedWithOutput {
            tool,
            termination,
            output: String::from_utf8_lossy(&completed.stderr).trim().to_owned(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::process::{ScriptedRunner, Termination};

    #[test]
    fn a_withheld_failure_repeats_neither_output_nor_arguments() {
        let runner = ScriptedRunner::new([ScriptedRunner::failing(1, "private-bytes")]);
        let invocation = Invocation::new("gh").argument("secret-argument").input(b"private-bytes");
        let error = checked_output(&runner, &invocation, FailureOutput::Withheld).unwrap_err();
        let message = error.to_string();
        assert!(message.contains("gh") && message.contains("exit code 1"), "{message}");
        assert!(!message.contains("private-bytes") && !message.contains("secret-argument"));
    }

    #[test]
    fn a_caller_tells_an_exit_code_from_a_signal_without_reading_the_message() {
        let signalled =
            Completed { termination: Termination::Signal, stdout: Vec::new(), stderr: Vec::new() };
        let runner = ScriptedRunner::new([ScriptedRunner::failing(2, ""), signalled]);
        let failure = || {
            checked_output(&runner, &Invocation::new("gh"), FailureOutput::Withheld).unwrap_err()
        };
        let exited = failure();
        assert!(
            matches!(exited, ProcessError::Failed { termination: Termination::Exit(2), .. }),
            "{exited}"
        );
        let signalled = failure();
        assert!(
            matches!(signalled, ProcessError::Failed { termination: Termination::Signal, .. }),
            "{signalled}"
        );
    }

    #[test]
    fn a_reported_failure_repeats_the_standard_error() {
        let runner = ScriptedRunner::new([ScriptedRunner::failing(1, "HTTP 404: Not Found\n")]);
        let error = checked_output(&runner, &Invocation::new("gh"), FailureOutput::Reported);
        assert!(error.unwrap_err().to_string().contains("HTTP 404: Not Found"));
    }
}
