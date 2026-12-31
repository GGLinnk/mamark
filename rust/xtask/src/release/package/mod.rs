//! Staging of the download files of one build.

mod desktop;
mod distribution;
mod distribution_kind;
mod error;
mod ios;
mod prepare_bundle;
mod sdk;
mod web;

pub use distribution::{PackageRequest, package};
pub use distribution_kind::DistributionKind;
pub use error::PackageError;
pub use prepare_bundle::prepare_bundle;
