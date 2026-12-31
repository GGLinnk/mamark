//! Symbolic links for the tests of the guards that refuse them.

use std::path::Path;

/// Windows lets an account create links only in developer mode or as administrator.
const REFUSAL: &str = "this test needs the right to create symbolic links";

pub fn link_file(target: &Path, link: &Path) {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_file(target, link);
    made.expect(REFUSAL);
}

pub fn link_directory(target: &Path, link: &Path) {
    #[cfg(unix)]
    let made = std::os::unix::fs::symlink(target, link);
    #[cfg(windows)]
    let made = std::os::windows::fs::symlink_dir(target, link);
    made.expect(REFUSAL);
}
