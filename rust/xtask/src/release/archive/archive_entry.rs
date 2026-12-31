use std::path::PathBuf;

/// A file or a directory and the name it takes inside an archive.
pub struct ArchiveEntry {
    pub source: PathBuf,
    pub label: String,
}

impl ArchiveEntry {
    /// Archive `source` under the name `label`.
    pub fn new(source: impl Into<PathBuf>, label: impl Into<String>) -> Self {
        Self { source: source.into(), label: label.into() }
    }
}
