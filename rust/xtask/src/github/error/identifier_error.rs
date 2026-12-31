/// A value that does not name what it should.
#[derive(Debug, thiserror::Error)]
pub enum IdentifierError {
    #[error("Repository must be owner/name")]
    Repository,
    #[error("the commit is not a full 40-digit lowercase hash")]
    Commit,
}
