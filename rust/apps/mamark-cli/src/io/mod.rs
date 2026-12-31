//! Bounded sequential input and non-overwriting output.

mod bounded_read;
mod constants;
mod error;
mod input_role;
mod png_output;
mod standard_stream;

pub use bounded_read::read;
pub use error::{ReadError, WriteError};
pub use input_role::InputRole;
pub use png_output::write_png;
pub use standard_stream::is_standard_stream;
