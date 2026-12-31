/// A workflow run that has no Android version code.
#[derive(Debug, thiserror::Error)]
pub enum VersionCodeError {
    #[error("Invalid workflow run number: it starts at 1")]
    RunNumber,
    #[error("Invalid workflow run attempt: it lies between 1 and {maximum}")]
    Attempt { maximum: u64 },
    #[error("Android versionCode range exhausted")]
    Exhausted,
}
