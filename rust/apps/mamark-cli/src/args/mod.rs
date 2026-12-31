//! The arguments, each settable by its flag or by its `MAMARK_` variable.

mod cli;
mod command;
mod constants;
mod decode_bounds;
mod environment_notices;
mod font_args;
mod image_io;
mod key_conflict;
mod refuse_command_line;
mod visible_args;

pub use cli::Cli;
pub use command::Command;
pub use decode_bounds::DecodeBounds;
pub use environment_notices::environment_notices;
pub use font_args::FontArgs;
pub use image_io::ImageIo;
pub use refuse_command_line::refuse_command_line;
pub use visible_args::VisibleArgs;
