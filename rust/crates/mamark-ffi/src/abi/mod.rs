//! The foreign interface: every unsafe block of the library.
#![allow(unsafe_code)]

mod constants;
mod foreign_input;
mod last_error;
mod mamark_buffer;
mod mamark_result;
mod mark;
mod panic_guard;
mod preview;
mod verify;
mod version;

pub use last_error::mamark_last_error_code;
pub use mamark_buffer::{MamarkBuffer, mamark_buffer_free};
pub use mamark_result::MamarkResult;
pub use mark::mamark_mark;
pub use preview::mamark_preview;
pub use verify::mamark_verify;
pub use version::mamark_abi_version;
