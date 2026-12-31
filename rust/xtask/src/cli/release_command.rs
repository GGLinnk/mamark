use std::path::PathBuf;

use clap::Subcommand;

use crate::release::{Arch, DistributionKind, Platform};

/// Commands on the distribution files of a build.
#[derive(Subcommand)]
pub enum ReleaseCommand {
    /// Stage the download files of one build.
    Package {
        /// Distribution to stage.
        #[arg(env = "XTASK_KIND")]
        kind: DistributionKind,
        /// Root of the built checkout.
        #[arg(long, env = "XTASK_ROOT")]
        root: PathBuf,
        /// Staging directory, outside the directories being archived.
        #[arg(long, env = "XTASK_OUTPUT")]
        output: PathBuf,
        /// Operating system of the build.
        #[arg(long, env = "XTASK_PLATFORM", default_value = "Linux")]
        platform: Platform,
        /// Processor of the build.
        #[arg(long, env = "XTASK_ARCH", default_value = "X64")]
        arch: Arch,
    },
    /// Keep the C SDK library out of the installers, as Tauri runs it before bundling.
    PrepareBundle {
        /// Root of the built checkout.
        #[arg(long, env = "XTASK_ROOT")]
        root: PathBuf,
    },
    /// Publish built files as one prerelease.
    Publish {
        /// Directory holding one folder per distribution artifact.
        #[arg(long, env = "XTASK_ARTIFACTS")]
        artifacts: PathBuf,
        /// Empty directory receiving the release files.
        #[arg(long, env = "XTASK_OUTPUT")]
        output: PathBuf,
        /// Verified metadata written by `release source`.
        #[arg(long, env = "XTASK_SOURCE_RUN")]
        source_run: Option<PathBuf>,
        /// Downloads the release names, for a build published without `--source-run`.
        #[arg(long, env = "XTASK_SUITE", required_unless_present = "source_run")]
        suite: Option<String>,
    },
    /// Resolve an approved build and record its distribution artifacts.
    Source {
        /// Numeric ID of the validation run.
        #[arg(long, env = "XTASK_RUN_ID")]
        run_id: String,
        /// `needs` context of the validation workflow, as JSON.
        #[arg(long, env = "XTASK_RESULTS", default_value = "")]
        results: String,
        /// Description of the approved build to write.
        #[arg(long, env = "XTASK_OUTPUT")]
        output: PathBuf,
    },
}
