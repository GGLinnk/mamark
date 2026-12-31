use std::{cell::RefCell, collections::VecDeque, ffi::OsString};

use super::{CommandRunner, Completed, Invocation, ProcessError, Streams, Termination};

/// What a test sees of one program call.
pub struct RecordedInvocation {
    pub program: OsString,
    pub arguments: Vec<OsString>,
    pub input: Option<Vec<u8>>,
    pub streams: Streams,
}

impl RecordedInvocation {
    /// Program followed by its arguments, as text.
    pub fn command_line(&self) -> Vec<String> {
        std::iter::once(&self.program)
            .chain(&self.arguments)
            .map(|part| part.to_string_lossy().into_owned())
            .collect()
    }
}

/// Test double answering calls from a script, in order, and recording them.
pub struct ScriptedRunner {
    answers: RefCell<VecDeque<Completed>>,
    calls: RefCell<Vec<RecordedInvocation>>,
}

impl ScriptedRunner {
    pub fn new(answers: impl IntoIterator<Item = Completed>) -> Self {
        Self { answers: RefCell::new(answers.into_iter().collect()), calls: RefCell::default() }
    }

    pub fn succeeding(stdout: impl Into<Vec<u8>>) -> Completed {
        Completed { termination: Termination::Exit(0), stdout: stdout.into(), stderr: Vec::new() }
    }

    pub fn failing(code: i32, stderr: &str) -> Completed {
        Completed {
            termination: Termination::Exit(code),
            stdout: Vec::new(),
            stderr: stderr.into(),
        }
    }

    pub fn calls(&self) -> std::cell::Ref<'_, Vec<RecordedInvocation>> {
        self.calls.borrow()
    }
}

impl CommandRunner for ScriptedRunner {
    fn run(&self, invocation: &Invocation<'_>) -> Result<Completed, ProcessError> {
        self.calls.borrow_mut().push(RecordedInvocation {
            program: invocation.program.clone(),
            arguments: invocation.arguments.clone(),
            input: invocation.input.map(<[u8]>::to_vec),
            streams: invocation.streams,
        });
        let answer = self.answers.borrow_mut().pop_front();
        Ok(answer.expect("the test scripts one answer for every expected call"))
    }
}
