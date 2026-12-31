use clap::ValueEnum;

use super::Arch;
use crate::repository::SDK_LIBRARY;

/// Operating system of a build, spelled as `runner.os` of GitHub Actions.
#[derive(Clone, Copy, Debug, PartialEq, Eq, ValueEnum)]
pub enum Platform {
    #[value(name = "Linux")]
    Linux,
    #[value(name = "Windows")]
    Windows,
    #[value(name = "macOS")]
    MacOs,
}

impl Platform {
    /// Spelling in asset names.
    pub fn slug(self) -> &'static str {
        match self {
            Self::Linux => "linux",
            Self::Windows => "windows",
            Self::MacOs => "macos",
        }
    }

    /// Platform and processor, as asset names spell them.
    pub fn label(self, arch: Arch) -> String {
        format!("{}-{}", self.slug(), arch.slug())
    }

    /// File name of the built CLI.
    pub fn executable(self) -> &'static str {
        match self {
            Self::Windows => "mamark.exe",
            Self::Linux | Self::MacOs => "mamark",
        }
    }

    /// Libraries of the C SDK.
    pub fn libraries(self) -> Vec<String> {
        let (prefix, suffixes): (&str, &[&str]) = match self {
            Self::Windows => ("", &["dll", "dll.lib", "lib"]),
            Self::Linux => ("lib", &["so", "a"]),
            Self::MacOs => ("lib", &["dylib", "a"]),
        };
        suffixes.iter().map(|suffix| format!("{prefix}{SDK_LIBRARY}.{suffix}")).collect()
    }

    /// File name endings of the desktop installers.
    pub fn installers(self) -> &'static [&'static str] {
        match self {
            Self::Linux => &[".deb", ".rpm", ".AppImage"],
            Self::Windows => &[".exe", ".msi"],
            Self::MacOs => &[".dmg"],
        }
    }
}
