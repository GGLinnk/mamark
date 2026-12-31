//! The built binary and the synthetic files the command line tests share.

use std::path::{Path, PathBuf};
use std::process::Command;

pub const LABEL: &str = "SYNTHETIC CLI COPY";
pub const KEY: &str = "synthetic-cli-test-secret-0123456789";

/// The shared synthetic checkerboard, 512 x 384.
pub fn source() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../tests/fixtures/synthetic.png")
}

/// An empty directory owned by one test, removed when the test ends.
pub struct Scratch(PathBuf);

impl Scratch {
    pub fn new(test: &str) -> Self {
        let path = std::env::temp_dir().join(format!("mamark-cli-{}-{test}", std::process::id()));
        std::fs::create_dir(&path).unwrap();
        Self(path)
    }

    pub fn file(&self, name: &str) -> PathBuf {
        self.0.join(name)
    }
}

impl Drop for Scratch {
    fn drop(&mut self) {
        // Reported and not raised: a panic here would hide the result of the test.
        if let Err(error) = std::fs::remove_dir_all(&self.0) {
            eprintln!("cannot remove {}: {error}", self.0.display());
        }
    }
}

pub fn mamark() -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_mamark"));
    // Variables of the host must not decide the outcome of a test.
    for (name, _) in std::env::vars_os() {
        if name.to_string_lossy().starts_with("MAMARK_") {
            command.env_remove(name);
        }
    }
    command
}
