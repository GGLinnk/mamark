use std::path::PathBuf;

use clap::Subcommand;

/// Commands on the Android preview signing identity.
#[derive(Subcommand)]
pub enum SigningCommand {
    /// Create or reuse a long-lived preview key outside the repository.
    Init {
        /// Keystore to create or reuse [default: ~/.mamark/signing/debug.keystore].
        #[arg(long, env = "XTASK_KEYSTORE")]
        keystore: Option<PathBuf>,
        /// Also upload to this `owner/name` using the already authenticated GitHub CLI.
        #[arg(long, env = "XTASK_REPOSITORY")]
        repository: Option<String>,
    },
    /// Restore the pinned key from Actions secrets.
    Restore {
        /// Keystore to write.
        #[arg(long, env = "XTASK_KEYSTORE")]
        keystore: PathBuf,
    },
    /// Write a Tauri Android version override.
    Config {
        /// Tauri configuration file to write.
        #[arg(long, env = "XTASK_OUTPUT")]
        output: PathBuf,
    },
    /// Verify completed APKs and stage public release assets.
    Verify {
        /// Directory holding the built APKs.
        #[arg(long, env = "XTASK_APKS")]
        apks: PathBuf,
        /// Directory of the Android SDK build tools.
        #[arg(long, env = "XTASK_BUILD_TOOLS")]
        build_tools: PathBuf,
        /// Version override the APKs were built with.
        #[arg(long, env = "XTASK_CONFIG")]
        config: PathBuf,
        /// Keystore that signed the APKs.
        #[arg(long, env = "XTASK_KEYSTORE")]
        keystore: PathBuf,
        /// Directory receiving the files to publish.
        #[arg(long, env = "XTASK_OUTPUT")]
        output: PathBuf,
    },
}
