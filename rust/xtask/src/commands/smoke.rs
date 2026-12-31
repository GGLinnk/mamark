use std::path::Path;

use super::current_checkout::current_checkout;
use crate::{
    filesystem::{read, resolve},
    fixture::FIXTURE,
    process::SystemRunner,
    smoke::{KEY, LABEL, cli_checks, sdk_checks},
};

/// Run the CLI checks, then the SDK checks, on the committed synthetic image.
///
/// # Errors
///
/// A check fails.
pub fn smoke(binary: &Path) -> anyhow::Result<()> {
    let binary = resolve(binary)?;
    let fixture = FIXTURE.iter().fold(current_checkout()?, |path, part| path.join(part));
    let source = read(&fixture)?;
    cli_checks(&SystemRunner::default(), &binary, &source)?;
    println!(
        "PASS: CLI mark/verify/preview, binary pipes, wrong identity, no overwrite and \
         metadata removal"
    );
    // The libraries of the SDK are built next to the binary.
    let directory = binary.parent().unwrap_or(&binary);
    sdk_checks(directory, &source, KEY, LABEL)?;
    println!("PASS: foreign C ABI mark/preview/verify, visible-export parity and buffer ownership");
    Ok(())
}
