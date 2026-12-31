//! Persistent Android preview signing through the JDK, the Android SDK and the GitHub CLI.
//!
//! The standard Android debug alias and password are public conventions, not secrets.
//! The private keystore is secret and is never committed or published.
//! An interrupted `init` or `restore` removes the key it staged.
//! A forced kill, the quit signal or a closed Windows console can leave it in the temporary folder.
//! So can, on Windows, a program that holds the key open longer than its removal waits.

mod apk;
mod keystore;
mod version;

pub use apk::{StageRequest, verify_and_stage};
pub use keystore::{DEFAULT_KEYSTORE, initialize, restore, upload};
pub use version::write_android_config;
