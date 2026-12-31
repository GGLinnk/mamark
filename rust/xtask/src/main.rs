//! `cargo xtask`: signing, release, acceptance and generated files of the Mamark repository.
#![deny(unsafe_code)]

mod bindings;
mod cli;
mod commands;
mod digest;
mod environment;
mod filesystem;
mod fixture;
mod github;
mod json;
mod process;
mod release;
mod repository;
mod signing;
mod smoke;

use std::process::ExitCode;

use clap::{CommandFactory, FromArgMatches};

fn main() -> ExitCode {
    let command = cli::Cli::command();
    let matches = command.clone().get_matches();
    let arguments =
        cli::Cli::from_arg_matches(&matches).unwrap_or_else(|error| error.exit()).command;
    eprintln!("xtask {}", env!("CARGO_PKG_VERSION"));
    for (option, variable) in cli::environment_sources(&command, &matches) {
        eprintln!("xtask: {option} read from {variable}");
    }
    let area = arguments.area();
    match commands::dispatch(arguments) {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("{area}: {error:#}");
            ExitCode::FAILURE
        }
    }
}
