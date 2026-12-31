//! Command line of the tool; every argument can also come from its `XTASK_` variable.

mod arguments;
mod environment_sources;
mod release_command;
mod signing_command;

pub use arguments::{Cli, Command};
pub use environment_sources::environment_sources;
pub use release_command::ReleaseCommand;
pub use signing_command::SigningCommand;
