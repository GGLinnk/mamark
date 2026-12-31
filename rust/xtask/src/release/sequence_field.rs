use std::fmt;

/// A counter of a workflow run that release tags are built from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SequenceField {
    RunNumber,
    RunAttempt,
}

impl SequenceField {
    /// Name of the field in an answer of the Actions API.
    pub fn api_name(self) -> &'static str {
        match self {
            Self::RunNumber => "run_number",
            Self::RunAttempt => "run_attempt",
        }
    }
}

impl fmt::Display for SequenceField {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(match self {
            Self::RunNumber => "run number",
            Self::RunAttempt => "run attempt",
        })
    }
}
