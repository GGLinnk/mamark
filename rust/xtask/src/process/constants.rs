use std::time::Duration;

/// How often a running program is looked at, for its end or an interruption.
pub const WAIT_POLL: Duration = Duration::from_millis(20);
