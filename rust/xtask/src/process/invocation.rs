use std::ffi::OsString;

use crate::filesystem::file_name;

/// Where the standard output and error of a program go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Streams {
    Captured,
    Inherited,
}

/// One external program call.
pub struct Invocation<'input> {
    pub program: OsString,
    pub arguments: Vec<OsString>,
    /// Bytes written to standard input, which is inherited when absent.
    pub input: Option<&'input [u8]>,
    /// Variables set, or removed when the value is absent, on top of the inherited environment.
    pub environment: Vec<(&'static str, Option<OsString>)>,
    pub streams: Streams,
}

impl<'input> Invocation<'input> {
    /// A call without arguments, capturing its output.
    pub fn new(program: impl Into<OsString>) -> Self {
        Self {
            program: program.into(),
            arguments: Vec::new(),
            input: None,
            environment: Vec::new(),
            streams: Streams::Captured,
        }
    }

    /// Append one argument.
    pub fn argument(mut self, argument: impl Into<OsString>) -> Self {
        self.arguments.push(argument.into());
        self
    }

    /// Append arguments in order.
    pub fn arguments<A: Into<OsString>>(mut self, arguments: impl IntoIterator<Item = A>) -> Self {
        self.arguments.extend(arguments.into_iter().map(Into::into));
        self
    }

    /// Feed these bytes to standard input.
    pub fn input(mut self, input: &'input [u8]) -> Self {
        self.input = Some(input);
        self
    }

    /// Set a variable for the program, or remove it when the value is absent.
    pub fn variable(mut self, name: &'static str, value: Option<&str>) -> Self {
        self.environment.push((name, value.map(OsString::from)));
        self
    }

    /// Let the program write to the output and error of this tool.
    pub fn inherit_streams(mut self) -> Self {
        self.streams = Streams::Inherited;
        self
    }

    /// File name of the program, the only part of the call an error message repeats.
    pub fn tool(&self) -> String {
        file_name(std::path::Path::new(&self.program))
    }
}
