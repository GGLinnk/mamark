/// What the error of a failed program repeats of that program's standard error.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FailureOutput {
    /// Nothing: the program handled private key material.
    Withheld,
    /// Its standard error.
    Reported,
}
