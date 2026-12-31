use super::constants::{KEY_ARGUMENT, KEY_VARIABLE};
use clap::parser::ValueSource;
use clap::{ArgMatches, Parser};

/// The key variable as the argument parser reads it, even when the flag overrides it.
#[derive(Parser)]
struct EnvironmentKey {
    #[arg(long, env = KEY_VARIABLE, hide_env_values = true)]
    key: Option<String>,
}

/// A warning when the flag and the variable hold two secrets, naming both and showing neither.
pub(super) fn key_conflict(matches: &ArgMatches) -> Option<String> {
    let flag = matches.try_get_one::<String>(KEY_ARGUMENT).ok().flatten()?;
    if matches.value_source(KEY_ARGUMENT) != Some(ValueSource::CommandLine) {
        return None;
    }
    match EnvironmentKey::try_parse_from([env!("CARGO_BIN_NAME")]) {
        Ok(environment) => environment
            .key
            .filter(|variable| variable != flag)
            .map(|_| format!("warning: --key and {KEY_VARIABLE} differ; --key is used")),
        // The parser's own message could repeat the value, so only its kind is told.
        Err(error) => Some(format!(
            "warning: --key is used; {KEY_VARIABLE} cannot be compared with it ({:?})",
            error.kind()
        )),
    }
}
