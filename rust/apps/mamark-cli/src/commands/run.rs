use super::mark::mark;
use super::preview::preview;
use super::verify::verify;
use super::{CommandError, Outcome};
use crate::args::Command;
use mamark_core::ResourceLimits;

/// Run one command to its end.
///
/// # Errors
///
/// The first fault of the files, the settings or the image.
pub fn run(command: Command) -> Result<Outcome, CommandError> {
    match command {
        Command::Mark { io, visible, bounds, key, no_invisible } => {
            mark(io, visible, bounds.into(), key.unwrap_or_default(), !no_invisible)
        }
        Command::Preview { io, visible, bounds, max_edge, max_preview_edge } => {
            let limits = ResourceLimits { max_preview_edge, ..bounds.into() };
            preview(io, visible, limits, max_edge)
        }
        Command::Verify { input, label, key, json, bounds } => {
            verify(&input, label, key, json, bounds.into())
        }
    }
}
