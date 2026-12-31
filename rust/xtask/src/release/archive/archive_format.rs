use crate::release::Platform;

/// Container of a download archive.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArchiveFormat {
    Zip,
    /// Keeps permission bits and symbolic links.
    TarGz,
}

impl ArchiveFormat {
    /// Format the users of a platform can open with its own tools.
    pub fn of(platform: Platform) -> Self {
        match platform {
            Platform::Windows => Self::Zip,
            Platform::Linux | Platform::MacOs => Self::TarGz,
        }
    }

    /// File name ending, without the leading dot.
    pub fn extension(self) -> &'static str {
        match self {
            Self::Zip => "zip",
            Self::TarGz => "tar.gz",
        }
    }
}
