use std::{
    io::{self, Read, Write},
    process::{Child, Command, ExitStatus, Stdio},
    thread::{self, JoinHandle},
};

use super::{
    CommandRunner, Completed, Interruption, Invocation, ProcessError, Streams, constants::WAIT_POLL,
};

/// Runs programs found on `PATH` or at the given path.
#[derive(Default)]
pub struct SystemRunner {
    /// Never raised unless the runner was made to stop on request.
    interruption: Interruption,
}

impl SystemRunner {
    /// A runner that, once interrupted, kills the running program and starts no other.
    pub fn stoppable(interruption: Interruption) -> Self {
        Self { interruption }
    }

    /// Wait for the end of a program, killing it if the command is interrupted meanwhile.
    fn wait(
        &self,
        program: &mut impl Running,
        invocation: &Invocation<'_>,
    ) -> Result<ExitStatus, ProcessError> {
        let failure = |source| ProcessError::Wait { tool: invocation.tool(), source };
        loop {
            if let Some(status) = program.try_wait().map_err(failure)? {
                return Ok(status);
            }
            if self.interruption.requested() {
                // A program that ended in between cannot be killed, and needs no killing.
                if let Err(source) = program.kill()
                    && program.try_wait().map_err(failure)?.is_none()
                {
                    return Err(ProcessError::StillRunning { tool: invocation.tool(), source });
                }
                return program.wait().map_err(failure);
            }
            thread::sleep(WAIT_POLL);
        }
    }
}

/// A started program, as far as waiting for it and ending it go.
trait Running {
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>>;
    fn kill(&mut self) -> io::Result<()>;
    fn wait(&mut self) -> io::Result<ExitStatus>;
}

impl Running for Child {
    fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
        Child::try_wait(self)
    }

    fn kill(&mut self) -> io::Result<()> {
        Child::kill(self)
    }

    fn wait(&mut self) -> io::Result<ExitStatus> {
        Child::wait(self)
    }
}

/// The error of an interrupted call: a program left running outweighs the interruption.
fn interrupted(status: Result<ExitStatus, ProcessError>, tool: String) -> ProcessError {
    match status {
        Err(error @ ProcessError::StillRunning { .. }) => error,
        _ => ProcessError::Interrupted { tool },
    }
}

impl CommandRunner for SystemRunner {
    fn run(&self, invocation: &Invocation<'_>) -> Result<Completed, ProcessError> {
        if self.interruption.requested() {
            return Err(ProcessError::InterruptedBeforeStart { tool: invocation.tool() });
        }
        let mut command = Command::new(&invocation.program);
        command.args(&invocation.arguments);
        for (name, value) in &invocation.environment {
            match value {
                Some(value) => command.env(name, value),
                None => command.env_remove(name),
            };
        }
        if invocation.input.is_some() {
            command.stdin(Stdio::piped());
        }
        if invocation.streams == Streams::Captured {
            command.stdout(Stdio::piped()).stderr(Stdio::piped());
        }
        let mut child = command.spawn().map_err(|source| match source.kind() {
            io::ErrorKind::NotFound => ProcessError::NotFound { tool: invocation.tool() },
            _ => ProcessError::Start { tool: invocation.tool(), source },
        })?;
        let pipe = child.stdin.take();
        let stdout = child.stdout.take();
        let stderr = child.stderr.take();
        // Threads feed the input and drain the outputs, so that no full pipe can deadlock.
        let writer = pipe.zip(invocation.input).map(|(mut pipe, input)| {
            let input = input.to_vec();
            thread::spawn(move || pipe.write_all(&input))
        });
        let stdout = stdout.map(|pipe| thread::spawn(move || drain(pipe)));
        let stderr = stderr.map(|pipe| thread::spawn(move || drain(pipe)));
        let status = self.wait(&mut child, invocation);
        // A child of the program can hold a pipe open after it, so the wait ends on request.
        while !self.interruption.requested()
            && !(has_ended(&writer) && has_ended(&stdout) && has_ended(&stderr))
        {
            thread::sleep(WAIT_POLL);
        }
        if self.interruption.requested() {
            return Err(interrupted(status, invocation.tool()));
        }
        let (stdout, stderr, written) = (joined(stdout), joined(stderr), writer.map(join));
        let status = status?;
        let failure = |source| ProcessError::Output { tool: invocation.tool(), source };
        match written {
            // A program that exits without reading its input reports through its exit status.
            Some(Err(source)) if source.kind() != io::ErrorKind::BrokenPipe => {
                return Err(ProcessError::Input { tool: invocation.tool(), source });
            }
            _ => {}
        }
        Ok(Completed {
            termination: status.into(),
            stdout: stdout.map_err(failure)?,
            stderr: stderr.map_err(failure)?,
        })
    }
}

fn drain(mut pipe: impl Read) -> io::Result<Vec<u8>> {
    let mut content = Vec::new();
    pipe.read_to_end(&mut content)?;
    Ok(content)
}

/// Whether the thread of a pipe, if there is one, has nothing left to do.
fn has_ended<T>(worker: &Option<JoinHandle<T>>) -> bool {
    worker.as_ref().is_none_or(JoinHandle::is_finished)
}

fn join<T>(worker: JoinHandle<T>) -> T {
    worker.join().unwrap_or_else(|panic| std::panic::resume_unwind(panic))
}

/// Output of a drained stream, empty when the stream was not captured.
fn joined(worker: Option<JoinHandle<io::Result<Vec<u8>>>>) -> io::Result<Vec<u8>> {
    worker.map_or(Ok(Vec::new()), join)
}

#[cfg(test)]
mod tests {
    use std::{
        path::Path,
        time::{Duration, Instant},
    };

    use super::*;

    /// Longest a program may take to start, on a busy machine.
    const PATIENCE: Duration = Duration::from_secs(60);

    /// A program whose own child creates a file, then runs far longer than the test may take.
    ///
    /// The child holds the output pipes of the program and outlives it once it is killed.
    fn holding_its_output(folder: &Path, started: &Path) -> Invocation<'static> {
        if cfg!(windows) {
            let child = folder.join("child.cmd");
            std::fs::write(&child, "@type nul > \"%~dp0started\"\r\n@ping -n 15 127.0.0.1\r\n")
                .unwrap();
            let program = folder.join("program.cmd");
            std::fs::write(&program, "@cmd /c \"%~dp0child.cmd\"\r\n").unwrap();
            Invocation::new("cmd").argument("/c").argument(program)
        } else {
            Invocation::new("sh")
                .arguments(["-c", r#"sh -c 'touch "$0"; sleep 15' "$0"; true"#])
                .argument(started)
        }
    }

    /// A program the system refuses to end.
    struct Unkillable;

    impl Running for Unkillable {
        fn try_wait(&mut self) -> io::Result<Option<ExitStatus>> {
            Ok(None)
        }

        fn kill(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::PermissionDenied.into())
        }

        fn wait(&mut self) -> io::Result<ExitStatus> {
            unreachable!("a program that was not ended is not waited for")
        }
    }

    #[test]
    fn a_program_that_cannot_be_ended_is_reported_as_still_running() {
        let interruption = Interruption::default();
        interruption.raise();
        let runner = SystemRunner::stoppable(interruption);
        let status = runner.wait(&mut Unkillable, &Invocation::new("keytool"));
        let error = interrupted(status, "keytool".to_owned());
        assert_eq!(error.to_string(), "Interrupted, but keytool could not be ended and still runs");
    }

    #[test]
    fn a_missing_program_is_named() {
        let invocation = Invocation::new("mamark-tool-that-does-not-exist");
        let error = SystemRunner::default().run(&invocation).unwrap_err();
        assert!(matches!(error, ProcessError::NotFound { .. }), "{error}");
        assert_eq!(error.to_string(), "Required tool not found: mamark-tool-that-does-not-exist");
    }

    #[test]
    fn once_interrupted_nothing_is_started() {
        let interruption = Interruption::default();
        interruption.raise();
        let invocation = Invocation::new("mamark-tool-that-does-not-exist");
        let error = SystemRunner::stoppable(interruption).run(&invocation).unwrap_err();
        let expected = "Interrupted before running mamark-tool-that-does-not-exist";
        assert_eq!(error.to_string(), expected);
    }

    #[test]
    fn an_interruption_ends_the_call_without_waiting_for_the_program_or_its_children() {
        let directory = tempfile::tempdir().unwrap();
        let started = directory.path().join("started");
        let invocation = holding_its_output(directory.path(), &started);
        let interruption = Interruption::default();
        let caught = interruption.clone();
        let raiser = thread::spawn(move || {
            let start = Instant::now();
            while !started.exists() && start.elapsed() < PATIENCE {
                thread::sleep(WAIT_POLL);
            }
            assert!(started.exists(), "the program never started");
            caught.raise();
            Instant::now()
        });
        let error = SystemRunner::stoppable(interruption).run(&invocation).unwrap_err();
        let ended = Instant::now();
        assert!(matches!(error, ProcessError::Interrupted { .. }), "{error}");
        let after = ended.duration_since(raiser.join().unwrap());
        assert!(after < Duration::from_secs(5), "{after:?}");
    }
}
