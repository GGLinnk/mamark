use serde::{Serialize, Serializer};

/// Native architectures the preview APKs must cover, in name order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Abi {
    Arm64,
    X8664,
}

impl Abi {
    /// Every architecture, all of them required.
    pub const ALL: [Self; 2] = [Self::Arm64, Self::X8664];

    /// Name the Android SDK gives it.
    pub fn name(self) -> &'static str {
        match self {
            Self::Arm64 => "arm64-v8a",
            Self::X8664 => "x86_64",
        }
    }

    /// The supported architecture of that name.
    pub fn from_name(name: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|abi| abi.name() == name)
    }
}

impl Serialize for Abi {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_str(self.name())
    }
}
