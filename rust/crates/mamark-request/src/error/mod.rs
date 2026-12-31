#[macro_use]
mod numbered_codes;

mod application_error_code;
mod error_code;
mod failure;
mod failure_code;
mod request_error;

pub use application_error_code::ApplicationErrorCode;
pub use error_code::ErrorCode;
pub use failure::Failure;
pub use failure_code::FailureCode;
pub use request_error::RequestError;
