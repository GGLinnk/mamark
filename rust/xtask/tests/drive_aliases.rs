//! A folder of a checkout stays inside it under every name Windows gives its drive.
//!
//! The built tool runs against a synthetic checkout, without any program on `PATH`.
#![cfg(windows)]
#![forbid(unsafe_code)]

use std::{
    ffi::OsStr,
    fs,
    os::windows::fs::{symlink_dir, symlink_file},
    path::{Component, Path, PathBuf, Prefix},
    process::Command,
    sync::{Mutex, MutexGuard, PoisonError},
};

/// Held while a letter is substituted: two substitutions of one letter would both succeed.
static LETTERS: Mutex<()> = Mutex::new(());

/// A drive letter substituted for a folder, released when dropped.
struct SubstitutedDrive {
    letter: String,
    _exclusive: MutexGuard<'static, ()>,
}

impl SubstitutedDrive {
    /// Substitute the last free drive letter for a folder.
    fn of(folder: &Path) -> Self {
        let exclusive = LETTERS.lock().unwrap_or_else(PoisonError::into_inner);
        let substituted = |drive: &String| {
            !Path::new(&format!("{drive}\\")).exists()
                && substitute([OsStr::new(drive), folder.as_os_str()])
        };
        let drive = ('D'..='Z').rev().map(|letter| format!("{letter}:")).find(substituted);
        let letter = drive.expect("no drive letter could be substituted");
        let drive = Self { letter, _exclusive: exclusive };
        // Another program may have taken the letter at the same moment.
        assert_eq!(fs::canonicalize(drive.path("")).unwrap(), fs::canonicalize(folder).unwrap());
        drive
    }

    /// A path spelled from the root of the drive.
    fn path(&self, below: &str) -> String {
        format!("{}\\{below}", self.letter)
    }
}

impl Drop for SubstitutedDrive {
    fn drop(&mut self) {
        // A letter left behind disappears with the session of the user.
        substitute([OsStr::new(&self.letter), OsStr::new("/d")]);
    }
}

fn substitute(arguments: [&OsStr; 2]) -> bool {
    Command::new("subst").args(arguments).output().is_ok_and(|output| output.status.success())
}

/// The same folder through the administrative share of its drive.
fn shared(folder: &Path) -> PathBuf {
    let mut components = folder.components();
    let Some(Component::Prefix(prefix)) = components.next() else {
        panic!("{} has no drive letter", folder.display());
    };
    let Prefix::Disk(letter) = prefix.kind() else {
        panic!("{} has no drive letter", folder.display());
    };
    let root = PathBuf::from(format!(r"\\localhost\{}$\", char::from(letter)));
    let shared = root.join(components.skip(1).collect::<PathBuf>());
    assert!(shared.exists(), "this test needs the administrative share {}", root.display());
    shared
}

/// A folder holding a synthetic checkout, with an empty folder beside it to serve as `PATH`.
fn synthetic_checkout() -> (tempfile::TempDir, PathBuf) {
    let directory = tempfile::tempdir().unwrap();
    let checkout = directory.path().join("checkout");
    fs::create_dir_all(checkout.join("rust/crates/mamark-core")).unwrap();
    fs::write(checkout.join("rust/crates/mamark-core/Cargo.toml"), b"").unwrap();
    fs::create_dir_all(checkout.join("tools/existing")).unwrap();
    fs::create_dir(directory.path().join("no-programs")).unwrap();
    (directory, checkout)
}

/// What the tool says when it refuses, run from a folder of its own.
fn refusal(directory: &Path, from: &Path, arguments: &[&OsStr]) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(arguments)
        .current_dir(from)
        .env("PATH", directory.join("no-programs"))
        .output()
        .unwrap();
    assert!(!output.status.success(), "{arguments:?}");
    String::from_utf8_lossy(&output.stderr).into_owned()
}

fn assert_key_refused(directory: &Path, from: &Path, keystore: &OsStr) {
    let arguments = ["signing", "init", "--keystore"].map(OsStr::new);
    let report = refusal(directory, from, &[&arguments[..], &[keystore]].concat());
    assert!(report.contains("outside the source checkout"), "{keystore:?}: {report}");
}

#[test]
fn a_substituted_drive_does_not_hide_the_checkout_of_a_key() {
    let (directory, checkout) = synthetic_checkout();
    let drive = SubstitutedDrive::of(&checkout.join("tools"));
    for below in [r"debug.keystore", r"existing\debug.keystore", r"missing\keys\debug.keystore"] {
        assert_key_refused(directory.path(), directory.path(), drive.path(below).as_ref());
        // The same place, relative to the root of the drive as current folder.
        let root = PathBuf::from(drive.path(""));
        assert_key_refused(directory.path(), &root, below.as_ref());
    }
    let drive_relative = format!("{}debug.keystore", drive.letter);
    assert_key_refused(directory.path(), directory.path(), drive_relative.as_ref());
    assert!(!checkout.join("tools/missing").exists(), "a folder was left behind");
    assert_eq!(fs::read_dir(checkout.join("tools")).unwrap().count(), 1);
}

#[test]
fn a_relative_link_on_a_substituted_drive_does_not_hide_the_checkout_of_a_key() {
    let (directory, checkout) = synthetic_checkout();
    let outside = directory.path().join("outside");
    fs::create_dir(&outside).unwrap();
    // Windows follows these from the real folder, so they climb above the root of the drive.
    let refusal = "this test needs the right to create symbolic links";
    symlink_dir(r"..\checkout\tools", outside.join("folder")).expect(refusal);
    symlink_file(r"..\checkout\tools\debug.keystore", outside.join("file")).expect(refusal);
    let drive = SubstitutedDrive::of(&outside);
    for below in [r"folder\debug.keystore", r"folder\missing\debug.keystore", "file"] {
        assert_key_refused(directory.path(), directory.path(), drive.path(below).as_ref());
    }
    assert!(!checkout.join("tools/missing").exists(), "a folder was left behind");
}

#[test]
fn a_chain_of_links_through_a_substituted_drive_does_not_hide_the_checkout_of_a_key() {
    let (directory, checkout) = synthetic_checkout();
    let outside = directory.path().join("outside");
    fs::create_dir(&outside).unwrap();
    let refusal = "this test needs the right to create symbolic links";
    // Windows follows the second link from the real folder, above the root of the drive.
    symlink_file(r"..\checkout\tools\debug.keystore", outside.join("second")).expect(refusal);
    let drive = SubstitutedDrive::of(&outside);
    let first = directory.path().join("first");
    symlink_file(drive.path("second"), &first).expect(refusal);
    assert_key_refused(directory.path(), directory.path(), first.as_os_str());
    assert!(!checkout.join("tools/debug.keystore").exists(), "a key was written");
}

#[test]
fn a_share_of_the_drive_does_not_hide_the_checkout_of_a_key() {
    let (directory, checkout) = synthetic_checkout();
    let keystore = shared(&checkout).join(r"missing\debug.keystore");
    assert_key_refused(directory.path(), directory.path(), keystore.as_os_str());
    assert!(!checkout.join("missing").exists(), "a folder was left behind");
}

#[test]
fn another_name_of_the_drive_does_not_hide_an_archived_folder() {
    let (directory, checkout) = synthetic_checkout();
    let drive = SubstitutedDrive::of(&checkout);
    let through_drive = PathBuf::from(drive.path(r"target\assets"));
    let through_share = shared(&checkout).join(r"target\assets");
    let plain = checkout.join(r"target\assets");
    for (root, output) in
        [(&checkout, &through_drive), (&checkout, &through_share), (&shared(&checkout), &plain)]
    {
        let arguments = [
            OsStr::new("release"),
            OsStr::new("package"),
            OsStr::new("web"),
            OsStr::new("--root"),
            root.as_os_str(),
            OsStr::new("--output"),
            output.as_os_str(),
        ];
        let report = refusal(directory.path(), directory.path(), &arguments);
        let expected = "Staging must not be inside a directory being archived";
        assert!(report.contains(expected), "{} {}: {report}", root.display(), output.display());
    }
    assert!(!checkout.join("target").exists(), "a folder was left behind");
}
