use clap::{ArgMatches, parser::ValueSource};

/// The arguments whose value came from a variable, as `(option, variable)` pairs.
pub fn environment_sources(command: &clap::Command, matches: &ArgMatches) -> Vec<(String, String)> {
    let mut found: Vec<_> = command
        .get_arguments()
        .filter(|argument| {
            matches.value_source(argument.get_id().as_str()) == Some(ValueSource::EnvVariable)
        })
        .filter_map(|argument| {
            let option = argument.get_long().unwrap_or(argument.get_id().as_str()).to_owned();
            Some((option, argument.get_env()?.to_string_lossy().into_owned()))
        })
        .collect();
    if let Some((name, matches)) = matches.subcommand()
        && let Some(command) = command.find_subcommand(name)
    {
        found.extend(environment_sources(command, matches));
    }
    found
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;
    use crate::cli::Cli;

    #[test]
    fn a_value_typed_on_the_command_line_is_not_reported() {
        let command = Cli::command();
        let words = ["xtask", "signing", "config", "--output", "config.json"];
        let matches = command.clone().try_get_matches_from(words).unwrap();
        assert!(environment_sources(&command, &matches).is_empty());
    }
}
