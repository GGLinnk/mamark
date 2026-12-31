use clap::Args;
use std::path::PathBuf;

/// Where an image is read and its PNG written.
#[derive(Args)]
pub struct ImageIo {
    /// Image file name, or '-' for standard input.
    #[arg(short, long, env = "MAMARK_INPUT", hide_env_values = true)]
    pub input: PathBuf,
    /// New PNG file name, or '-' for binary standard output.
    ///
    /// An existing file is never overwritten.
    #[arg(short, long, env = "MAMARK_OUTPUT", hide_env_values = true)]
    pub output: PathBuf,
}
