//! Verification of the built APKs and staging of those that pass.

mod abi;
mod apk_report;
mod constants;
mod error;
mod inspect_apk;
mod signer_digest;
mod verify_and_stage;

pub use apk_report::ApkReport;
pub use error::{ApkError, SignerError, StageError};
pub use verify_and_stage::{StageRequest, verify_and_stage};
