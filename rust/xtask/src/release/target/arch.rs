use clap::ValueEnum;

/// Processor of a build, spelled as `runner.arch` of GitHub Actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Arch {
    #[value(name = "X64")]
    X64,
    #[value(name = "ARM64")]
    Arm64,
}

impl Arch {
    /// Spelling in asset names.
    pub fn slug(self) -> &'static str {
        match self {
            Self::X64 => "x86_64",
            Self::Arm64 => "arm64",
        }
    }
}
