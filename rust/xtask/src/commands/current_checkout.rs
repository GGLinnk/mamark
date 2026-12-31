use std::path::PathBuf;

use anyhow::Context;

use crate::repository::containing_checkout;

/// The checkout the tool is run from.
///
/// # Errors
///
/// The current folder cannot be read, or lies in no checkout.
pub fn current_checkout() -> anyhow::Result<PathBuf> {
    let here = std::env::current_dir().context("cannot read the current folder")?;
    containing_checkout(&here)?.context("run this command from inside a mamark checkout")
}
