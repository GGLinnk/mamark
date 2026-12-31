use super::constants::KEY_VARIABLE;
use super::{DecodeBounds, ImageIo, VisibleArgs};
use clap::Subcommand;
use clap::builder::BoolishValueParser;
use mamark_core::{MaximumEdge, ResourceLimits};
use std::path::PathBuf;

/// What to do, with its arguments.
#[derive(Subcommand)]
pub enum Command {
    /// Generate a protected PNG.
    ///
    /// Use '-' to read standard input or write standard output.
    Mark {
        #[command(flatten)]
        io: ImageIo,
        #[command(flatten)]
        visible: VisibleArgs,
        #[command(flatten)]
        bounds: DecodeBounds,
        /// Secret the invisible mark is bound to.
        #[arg(long, env = KEY_VARIABLE, hide_env_values = true)]
        key: Option<String>,
        /// Embed no invisible mark.
        #[arg(
            long,
            env = "MAMARK_NO_INVISIBLE",
            hide_env_values = true,
            value_parser = BoolishValueParser::new()
        )]
        no_invisible: bool,
    },
    /// Render the visible layer without requiring or embedding a secret.
    Preview {
        #[command(flatten)]
        io: ImageIo,
        #[command(flatten)]
        visible: VisibleArgs,
        #[command(flatten)]
        bounds: DecodeBounds,
        /// Longest edge of the preview, in pixels.
        ///
        /// A smaller image is never enlarged.
        #[arg(
            long,
            env = "MAMARK_MAX_EDGE",
            hide_env_values = true,
            default_value_t = MaximumEdge::default().value(),
            value_parser = str::parse::<u32>
        )]
        max_edge: u32,
        /// Largest `--max-edge` accepted.
        #[arg(
            long,
            env = "MAMARK_MAX_PREVIEW_EDGE",
            hide_env_values = true,
            default_value_t = ResourceLimits::default().max_preview_edge,
            value_parser = str::parse::<u32>
        )]
        max_preview_edge: u32,
    },
    /// Check an image for the invisible mark of a label and a key.
    ///
    /// The exit status is 0 when detected, 2 otherwise, and 1 on an error.
    Verify {
        /// Image file name, or '-' for standard input.
        #[arg(short, long, env = "MAMARK_INPUT", hide_env_values = true)]
        input: PathBuf,
        /// Label the image was marked with.
        #[arg(long, env = "MAMARK_LABEL", hide_env_values = true)]
        label: String,
        /// Secret the image was marked with.
        #[arg(long, env = KEY_VARIABLE, hide_env_values = true)]
        key: String,
        /// Print the report as JSON.
        #[arg(
            long,
            env = "MAMARK_JSON",
            hide_env_values = true,
            value_parser = BoolishValueParser::new()
        )]
        json: bool,
        #[command(flatten)]
        bounds: DecodeBounds,
    },
}
