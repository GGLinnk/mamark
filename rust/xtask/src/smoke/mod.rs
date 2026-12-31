//! Acceptance of a built CLI and C SDK on synthetic images only.

mod cli_checks;
mod constants;
mod error;
mod sdk;

pub use cli_checks::cli_checks;
pub use constants::{KEY, LABEL};
pub use error::SmokeError;
pub use sdk::{SdkError, SdkFunction, sdk_checks};
