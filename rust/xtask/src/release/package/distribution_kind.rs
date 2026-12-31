use clap::ValueEnum;

/// Which distribution files to stage.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum DistributionKind {
    /// Command line tool and C SDK archives.
    Sdk,
    /// Desktop installers.
    Desktop,
    /// Web application and WASM library archives.
    Web,
    /// iOS simulator application archive.
    Ios,
}
