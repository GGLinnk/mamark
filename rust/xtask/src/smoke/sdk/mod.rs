//! Acceptance of a built C SDK, loaded as a foreign program loads it.

mod checks;
mod error;
mod foreign_sdk;
mod function;
mod library;

pub use checks::sdk_checks;
pub use error::SdkError;
pub use function::SdkFunction;
