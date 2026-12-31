/// Artifacts that cannot make a release.
#[derive(Debug, thiserror::Error)]
pub enum SelectionError {
    #[error("Distribution is expired: {name}")]
    Expired { name: String },
    #[error("Distribution has no content: {name}")]
    Empty { name: String },
    #[error("Distribution listed without its size: {name}")]
    UnknownSize { name: String },
    #[error("Ambiguous distribution artifact: {name}")]
    Ambiguous { name: String },
    #[error("Invalid artifact identifier: {name}")]
    Identifier { name: String },
    #[error("A distribution belongs to another build: {name}")]
    OtherBuild { name: String },
    #[error("A distribution was built from another commit: {name}")]
    OtherCommit { name: String },
    #[error("Unsafe distribution name: {name}")]
    UnsafeName { name: String },
    #[error("This build has no release-ready distributions; nothing will be rebuilt automatically")]
    NoDistribution,
}
