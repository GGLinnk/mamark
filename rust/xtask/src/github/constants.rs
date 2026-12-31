use std::sync::LazyLock;

use regex::Regex;

/// The GitHub command line program.
pub const GH: &str = "gh";

pub const HEXADECIMAL_DIGITS: usize = 40;
/// Digits of the abbreviated form that release tags carry.
pub const TAG_DIGITS: usize = 7;

/// A repository written `owner/name`.
pub static REPOSITORY_NAME: LazyLock<Regex> = LazyLock::new(|| {
    Regex::new(r"\A[A-Za-z0-9_.-]+/[A-Za-z0-9_.-]+\z").expect("the pattern is a valid literal")
});
