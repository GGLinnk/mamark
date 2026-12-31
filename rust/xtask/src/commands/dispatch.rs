use super::{release::release, signing::signing, smoke::smoke};
use crate::{bindings::bindings, cli::Command, fixture::generate};

/// Run the command the command line asked for.
///
/// # Errors
///
/// The command fails.
pub fn dispatch(command: Command) -> anyhow::Result<()> {
    match command {
        Command::Signing(command) => signing(command),
        Command::Release(command) => release(command),
        Command::Smoke { binary } => smoke(&binary),
        Command::Bindings { root, check } => {
            for file in bindings(&root, check)? {
                eprintln!("bindings: wrote {}", file.display());
            }
            if check {
                eprintln!("bindings: the constants of the interface state the Rust ones");
            }
            Ok(())
        }
        Command::Fixture { output } => {
            generate(&output)?;
            eprintln!("fixture: wrote {}", output.display());
            Ok(())
        }
    }
}
