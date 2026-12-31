use std::path::Path;

use serde::{Deserialize, Serialize};

use super::SourceRunError;
use crate::filesystem::read;

/// An approved build whose distribution files are published, as `release source` records it.
#[derive(Debug, Serialize, Deserialize)]
pub struct SourceRun {
    pub repository: String,
    pub sha: String,
    pub run_id: String,
    pub run_number: String,
    pub run_attempt: String,
    pub suite: String,
    pub artifacts: Vec<ArtifactReference>,
}

/// An Actions artifact of the approved build.
#[derive(Debug, Serialize, Deserialize, PartialEq, Eq)]
pub struct ArtifactReference {
    pub id: u64,
    pub name: String,
}

impl SourceRun {
    /// Read the description `release source` wrote.
    ///
    /// # Errors
    ///
    /// The file cannot be read or does not describe a source run.
    pub fn read(path: &Path) -> Result<Self, SourceRunError> {
        serde_json::from_slice(&read(path)?)
            .map_err(|source| SourceRunError::Invalid { path: path.to_path_buf(), source })
    }
}
