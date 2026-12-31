//! Publication of already built distributions as one GitHub prerelease.

mod collect;
mod error;
mod origin;
mod publication;

pub use error::{CollectError, PublishError};
pub use origin::Origin;
pub use publication::{PublishRequest, publish};
