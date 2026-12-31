//! The commands of the interface: thin wrappers over functions that need no runtime.

mod error;
pub(crate) mod mark_png;
pub(crate) mod preview;
mod proposed_file_name;
mod run_blocking;
pub(crate) mod save_png;
pub(crate) mod verify_mark;

use run_blocking::run_blocking;
