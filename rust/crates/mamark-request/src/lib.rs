//! The requests the adapters receive and the causes they answer with; no image is processed here.
#![forbid(unsafe_code)]

mod constants;
mod error;
mod identity;
mod optional_font;
mod parse_options;

pub use constants::{
    FILE_NAME_HEADER, FRAME_HEADER_BYTES, FRAME_MAGIC, MAX_OPTIONS_BYTES, TRANSPORT_VERSION,
};
pub use error::{ApplicationErrorCode, ErrorCode, Failure, FailureCode, RequestError};
pub use identity::Identity;
pub use optional_font::optional_font;
pub use parse_options::{
    check_options_length, identity, mark_options, parse_options, preview_options,
};
