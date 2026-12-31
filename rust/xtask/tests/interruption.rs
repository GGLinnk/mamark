//! An interrupted signing command leaves no staged private key.
//!
//! Real signals reach the built tool while a stand-in `keytool` holds it in the middle of its work.
#![cfg(unix)]
#![forbid(unsafe_code)]

use std::{
    fs,
    io::Read,
    os::unix::{fs::PermissionsExt, process::CommandExt},
    path::Path,
    process::{Child, Command, ExitStatus, Stdio},
    sync::{Mutex, MutexGuard, PoisonError},
    thread,
    time::{Duration, Instant},
};

/// Writes the key `-genkeypair` is asked for, announces itself, then waits to be interrupted.
const KEYTOOL: &str = r#"#!/bin/sh
previous=
for argument in "$@"; do
  if [ "$previous" = -keystore ]; then keystore=$argument; fi
  previous=$argument
done
case "$*" in
  *-genkeypair*) printf private > "$keystore" ;;
esac
touch "$MARKER"
exec sleep 30
"#;

/// Longest the stand-in may take to start, or the tool to end once interrupted.
const PATIENCE: Duration = Duration::from_secs(10);
const POLL: Duration = Duration::from_millis(20);

/// Held while a stand-in is written and while a process starts.
///
/// A process forked while a script is open for writing makes the system refuse to run that script.
static STARTING: Mutex<()> = Mutex::new(());

fn starting() -> MutexGuard<'static, ()> {
    STARTING.lock().unwrap_or_else(PoisonError::into_inner)
}

/// Who receives the signal: a terminal signals the whole group, `kill` one process.
#[derive(Clone, Copy, Debug)]
enum Target {
    Group,
    ToolAlone,
}

/// Wait until the stand-in runs, or report what the tool said if it ends first.
fn await_stand_in(tool: &mut Child, marker: &Path) {
    let start = Instant::now();
    while !marker.exists() {
        if let Some(status) = tool.try_wait().unwrap() {
            let mut report = String::new();
            tool.stderr.take().unwrap().read_to_string(&mut report).unwrap();
            panic!("the tool ended before keytool ran, {status}: {report}");
        }
        assert!(start.elapsed() < PATIENCE, "timed out waiting for the stand-in keytool");
        thread::sleep(POLL);
    }
}

fn entries(directory: &Path) -> usize {
    fs::read_dir(directory).unwrap().count()
}

/// Run a signing command up to the stand-in, interrupt it, and check what remains.
fn interrupt(command: &str, variables: &[(&str, &str)], signal: &str, target: Target) {
    let root = tempfile::tempdir().unwrap();
    let programs = root.path().join("bin");
    let temporary = root.path().join("tmp");
    fs::create_dir_all(&programs).unwrap();
    fs::create_dir_all(&temporary).unwrap();
    let keytool = programs.join("keytool");
    let lock = starting();
    fs::write(&keytool, KEYTOOL).unwrap();
    fs::set_permissions(&keytool, fs::Permissions::from_mode(0o755)).unwrap();
    let marker = root.path().join("started");
    let destination = root.path().join("keys/debug.keystore");
    let path = format!("{}:{}", programs.display(), std::env::var("PATH").unwrap());
    let mut tool = Command::new(env!("CARGO_BIN_EXE_xtask"))
        .args(["signing", command, "--keystore"])
        .arg(&destination)
        .envs(variables.iter().copied())
        .env("PATH", path)
        .env("TMPDIR", &temporary)
        .env("MARKER", &marker)
        .process_group(0)
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    drop(lock);
    await_stand_in(&mut tool, &marker);
    assert_eq!(entries(&temporary), 1, "the staging folder exists while keytool works");
    let receiver = match target {
        Target::Group => format!("-{}", tool.id()),
        Target::ToolAlone => tool.id().to_string(),
    };
    let mut kill = Command::new("kill");
    kill.args(["-s", signal, "--", &receiver]);
    let lock = starting();
    let mut sending = kill.spawn().unwrap();
    drop(lock);
    assert!(sending.wait().unwrap().success());
    let start = Instant::now();
    let status: ExitStatus = loop {
        if let Some(status) = tool.try_wait().unwrap() {
            break status;
        }
        assert!(start.elapsed() < PATIENCE, "{command} ignored {signal} to {target:?}");
        thread::sleep(POLL);
    };
    assert!(!status.success(), "{command} {signal} {target:?}");
    assert_eq!(entries(&temporary), 0, "{command} {signal} {target:?} left a staged key");
    assert!(!destination.exists(), "{command} {signal} {target:?} wrote a key");
}

const REQUESTS: [(&str, Target); 4] = [
    ("INT", Target::Group),
    ("INT", Target::ToolAlone),
    ("TERM", Target::ToolAlone),
    ("HUP", Target::Group),
];

#[test]
fn an_interrupted_init_leaves_no_staged_key() {
    for (signal, target) in REQUESTS {
        interrupt("init", &[], signal, target);
    }
}

#[test]
fn an_interrupted_restore_leaves_no_staged_key() {
    let pin = "ab".repeat(32);
    let variables = [
        ("ANDROID_DEBUG_KEYSTORE_B64", "cHJpdmF0ZQ=="),
        ("ANDROID_DEBUG_CERT_SHA256", pin.as_str()),
    ];
    for (signal, target) in REQUESTS {
        interrupt("restore", &variables, signal, target);
    }
}
