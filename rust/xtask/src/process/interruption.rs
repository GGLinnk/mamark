use std::sync::{
    Arc,
    atomic::{AtomicBool, Ordering},
};

use super::InterruptionError;

/// Whether the running command has been asked to stop.
///
/// Watching catches the request, so the command returns and removes what it staged.
/// A forced kill, the quit signal or closing the console window on Windows ends the process first.
#[derive(Clone, Default)]
pub struct Interruption(Arc<AtomicBool>);

impl Interruption {
    /// Catch Ctrl-C, Ctrl-Break and termination requests for the rest of the process.
    ///
    /// # Errors
    ///
    /// The handler cannot be installed.
    pub fn watch() -> Result<Self, InterruptionError> {
        let interruption = Self::default();
        let caught = interruption.clone();
        ctrlc::set_handler(move || caught.raise()).map_err(InterruptionError::Install)?;
        Ok(interruption)
    }

    /// Ask the command to stop.
    pub fn raise(&self) {
        self.0.store(true, Ordering::SeqCst);
    }

    /// Whether stopping has been asked for.
    pub fn requested(&self) -> bool {
        self.0.load(Ordering::SeqCst)
    }
}
