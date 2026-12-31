use super::Command;
use clap::Parser;

/// The `mamark` command line.
#[derive(Parser)]
#[command(name = "mamark", version, about = "Local image watermarking and visible preview")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn every_argument_has_the_variable_of_its_name_and_hides_its_value() {
        Cli::command().debug_assert();
        for subcommand in Cli::command().get_subcommands() {
            for argument in subcommand.get_arguments() {
                let long = argument.get_long().expect("every argument has a long name");
                let variable = format!("MAMARK_{}", long.to_uppercase().replace('-', "_"));
                let declared = argument.get_env().and_then(|name| name.to_str());
                assert_eq!(declared, Some(variable.as_str()), "{long}");
                assert!(argument.is_hide_env_values_set(), "{long}");
                assert!(argument.get_help().is_some(), "{long}");
            }
        }
    }
}
