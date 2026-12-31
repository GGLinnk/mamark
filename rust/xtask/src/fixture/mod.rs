//! The synthetic image shared by the acceptance tests.

mod constants;
mod error;
mod generate;

pub use constants::{COMMENT, FIXTURE};
pub use error::FixtureError;
pub use generate::generate;
