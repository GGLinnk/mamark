use std::time::Duration;

/// Flag of Windows that lets a directory be opened.
#[cfg(windows)]
pub const FILE_FLAG_BACKUP_SEMANTICS: u32 = 0x0200_0000;

/// Most dangling links followed one after another, as many as Linux follows in one path.
pub const MAXIMUM_LINK_HOPS: usize = 40;

/// Longest the removal of a private directory waits for whatever still holds one of its files.
pub const REMOVAL_PATIENCE: Duration = Duration::from_secs(5);
/// Pause between two attempts to remove a private directory.
pub const REMOVAL_POLL: Duration = Duration::from_millis(50);

/// Permission bits of a directory holding private key material.
#[cfg(unix)]
pub const PRIVATE_DIRECTORY_MODE: u32 = 0o700;
/// Permission bits of a private key file.
#[cfg(unix)]
pub const PRIVATE_FILE_MODE: u32 = 0o600;
