//! Distribution files of a build: staging, publication and promotion of an approved run.

mod archive;
mod asset;
mod constants;
mod package;
mod publish;
mod sequence_field;
mod source;
mod target;

pub use archive::ArchiveError;
pub use asset::AssetError;
pub use package::{DistributionKind, PackageError, PackageRequest, package, prepare_bundle};
pub use publish::{CollectError, Origin, PublishError, PublishRequest, publish};
pub use sequence_field::SequenceField;
pub use source::{
    ArtifactReference, RecordError, ResolveError, ResolveRequest, SelectionError, SourceRun,
    ValidationError, record, resolve,
};
pub use target::{Arch, Platform};
