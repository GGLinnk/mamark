use super::Cli;
use super::key_conflict::key_conflict;
use clap::parser::ValueSource;
use clap::{ArgMatches, CommandFactory};

/// What the user is told about the values the environment supplies, without showing any.
///
/// A variable left set could otherwise drop the invisible mark in silence.
pub fn environment_notices(matches: &ArgMatches) -> Vec<String> {
    let Some((name, matches)) = matches.subcommand() else {
        return Vec::new();
    };
    let command = Cli::command();
    let Some(subcommand) = command.find_subcommand(name) else {
        return Vec::new();
    };
    subcommand
        .get_arguments()
        .filter_map(|argument| {
            let source = matches.value_source(argument.get_id().as_str());
            let variable = argument.get_env()?.to_string_lossy();
            let long = argument.get_long()?;
            (source == Some(ValueSource::EnvVariable))
                .then(|| format!("--{long} is taken from {variable}"))
        })
        .chain(key_conflict(matches))
        .collect()
}
