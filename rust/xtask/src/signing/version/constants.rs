/// Base of the preview version codes, above every code Tauri derives from a version below 100.0.0.
pub const VERSION_CODE_BASE: u64 = 100_000_000;

/// Codes reserved for the attempts of one run.
pub const CODES_PER_RUN: u64 = 100;

/// Last attempt of one run that has its own code; attempts start at 1.
pub const MAX_ATTEMPT: u64 = CODES_PER_RUN - 1;

/// Largest version code Google Play accepts.
pub const MAX_VERSION_CODE: u64 = 2_100_000_000;
