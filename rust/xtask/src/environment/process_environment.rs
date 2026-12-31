use std::ffi::OsString;

use super::Environment;

/// The environment of the running process.
pub struct ProcessEnvironment;

impl Environment for ProcessEnvironment {
    fn lookup(&self, name: &str) -> Option<OsString> {
        std::env::var_os(name)
    }
}
