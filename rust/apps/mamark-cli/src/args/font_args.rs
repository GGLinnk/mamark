use clap::Args;
use mamark_core::ResourceLimits;
use std::path::PathBuf;

/// The optional font and its bound.
#[derive(Args)]
pub struct FontArgs {
    /// TrueType or OpenType font file; without one, the built-in font is used.
    #[arg(long, env = "MAMARK_FONT", hide_env_values = true)]
    pub font: Option<PathBuf>,
    /// Largest font file, in bytes.
    #[arg(
        long,
        env = "MAMARK_MAX_FONT_BYTES",
        hide_env_values = true,
        default_value_t = ResourceLimits::default().max_font_bytes,
        value_parser = str::parse::<usize>
    )]
    pub max_font_bytes: usize,
}
