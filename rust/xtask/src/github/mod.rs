//! Values that name things on GitHub.

mod commit_sha;
mod constants;
mod decimal;
mod error;
mod repository_name;

pub use commit_sha::CommitSha;
pub use constants::GH;
pub use decimal::is_decimal;
pub use error::IdentifierError;
pub use repository_name::RepositoryName;
