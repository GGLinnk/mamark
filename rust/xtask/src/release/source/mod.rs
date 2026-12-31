//! Resolution of an approved build through `gh`; nothing is compiled or fetched from elsewhere.

mod error;
mod record;
mod resolve;
mod select_artifacts;
mod source_run;
mod validate_run;

pub use error::{RecordError, ResolveError, SelectionError, SourceRunError, ValidationError};
pub use record::record;
pub use resolve::{ResolveRequest, resolve};
pub use source_run::{ArtifactReference, SourceRun};
