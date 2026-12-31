use super::Termination;

/// Outcome of a program that ran to its end.
#[derive(Debug)]
pub struct Completed {
    pub termination: Termination,
    pub stdout: Vec<u8>,
    pub stderr: Vec<u8>,
}

impl Completed {
    /// Whether the program exited with code zero.
    pub fn succeeded(&self) -> bool {
        self.termination == Termination::Exit(0)
    }
}
