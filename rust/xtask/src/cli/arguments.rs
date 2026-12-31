use std::path::PathBuf;

use clap::{Parser, Subcommand};

use super::{ReleaseCommand, SigningCommand};

/// Parsed command line.
#[derive(Parser)]
#[command(name = "xtask", version, about = "Signing, release and acceptance tooling of Mamark")]
pub struct Cli {
    #[command(subcommand)]
    pub command: Command,
}

/// The commands of the tool.
#[derive(Subcommand)]
pub enum Command {
    /// Persistent Android preview signing through the JDK, the Android SDK and GitHub CLI.
    #[command(subcommand)]
    Signing(SigningCommand),
    /// Stage, resolve and publish distribution files.
    #[command(subcommand)]
    Release(ReleaseCommand),
    /// Exercise a built `mamark` binary and the C SDK beside it on the synthetic image.
    Smoke {
        /// Path of the built `mamark` binary.
        #[arg(env = "XTASK_BINARY")]
        binary: PathBuf,
    },
    /// Write the constants of the interface from the Rust ones.
    Bindings {
        /// Root of the checkout.
        #[arg(long, env = "XTASK_ROOT")]
        root: PathBuf,
        /// Refuse a file that differs instead of writing it.
        #[arg(long, env = "XTASK_CHECK")]
        check: bool,
    },
    /// Write the synthetic test image.
    Fixture {
        /// PNG file to create or replace.
        #[arg(long, env = "XTASK_OUTPUT")]
        output: PathBuf,
    },
}

impl Command {
    /// Name that leads the error messages of a command.
    pub fn area(&self) -> &'static str {
        match self {
            Self::Signing(_) => "android-signing",
            Self::Release(ReleaseCommand::Source { .. }) => "release-source",
            Self::Release(
                ReleaseCommand::Package { .. }
                | ReleaseCommand::PrepareBundle { .. }
                | ReleaseCommand::Publish { .. },
            ) => "release-assets",
            Self::Bindings { .. } => "bindings",
            Self::Smoke { .. } => "smoke",
            Self::Fixture { .. } => "fixture",
        }
    }
}

#[cfg(test)]
mod tests {
    use clap::CommandFactory;

    use super::*;

    /// Every argument of the tool, with the name of the command declaring it.
    fn arguments(command: &clap::Command, found: &mut Vec<(String, clap::Arg)>) {
        for argument in command.get_arguments() {
            found.push((command.get_name().to_owned(), argument.clone()));
        }
        for child in command.get_subcommands() {
            arguments(child, found);
        }
    }

    #[test]
    fn every_argument_declares_its_prefixed_variable() {
        Cli::command().debug_assert();
        let mut found = Vec::new();
        arguments(&Cli::command(), &mut found);
        assert!(found.len() > 10);
        for (command, argument) in found {
            let variable = argument.get_env().and_then(|name| name.to_str());
            let expected = format!("XTASK_{}", argument.get_id().as_str().to_uppercase());
            assert_eq!(variable, Some(expected.as_str()), "{command} {}", argument.get_id());
        }
    }

    #[test]
    fn a_direct_publication_names_what_it_offers() {
        let words = "xtask release publish --artifacts a --output o".split(' ');
        let error = Cli::try_parse_from(words).err().map(|error| error.to_string());
        assert!(error.is_some_and(|message| message.contains("--suite")));
    }

    #[test]
    fn the_workflow_command_lines_parse() {
        for line in [
            "bindings --root . --check",
            "signing restore --keystore debug.keystore",
            "signing config --output config.json",
            "signing verify --apks a --build-tools b --config c --keystore d --output e",
            "release package sdk --root . --platform macOS --arch ARM64 --output o",
            "release package web --root . --output o",
            "release package desktop --root . --platform Windows --arch X64 --output o",
            "release package ios --root . --platform macOS --arch ARM64 --output o",
            "release prepare-bundle --root .",
            "release publish --artifacts a --output o --source-run s",
            "release publish --artifacts a --output o --suite web",
            "release source --run-id 1 --output o",
            "smoke target/release/mamark",
        ] {
            let words = std::iter::once("xtask").chain(line.split(' '));
            assert!(Cli::try_parse_from(words).is_ok(), "{line}");
        }
    }
}
