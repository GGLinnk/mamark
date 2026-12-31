//! The `mamark` command line.
#![forbid(unsafe_code)]

mod args;
mod commands;
mod io;

use clap::{CommandFactory, FromArgMatches};
use std::process::ExitCode;

fn main() -> ExitCode {
    let matches = match args::Cli::command().try_get_matches() {
        Ok(matches) => matches,
        Err(error) => args::refuse_command_line(error),
    };
    let cli = match args::Cli::from_arg_matches(&matches) {
        Ok(cli) => cli,
        Err(error) => args::refuse_command_line(error),
    };
    for notice in args::environment_notices(&matches) {
        eprintln!("mamark: {notice}");
    }
    match commands::run(cli.command) {
        Ok(outcome) => outcome.into(),
        Err(error) => {
            eprintln!("mamark: {:#}", anyhow::Error::new(error));
            ExitCode::FAILURE
        }
    }
}
