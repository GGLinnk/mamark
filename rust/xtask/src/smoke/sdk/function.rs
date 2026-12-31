use std::fmt;

/// A function of the C ABI, as `rust/crates/mamark-ffi/include/mamark.h` declares it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SdkFunction {
    AbiVersion,
    Mark,
    Preview,
    Verify,
    BufferFree,
}

impl SdkFunction {
    /// Exported name.
    pub fn symbol(self) -> &'static str {
        match self {
            Self::AbiVersion => "mamark_abi_version",
            Self::Mark => "mamark_mark",
            Self::Preview => "mamark_preview",
            Self::Verify => "mamark_verify",
            Self::BufferFree => "mamark_buffer_free",
        }
    }
}

impl fmt::Display for SdkFunction {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(self.symbol())
    }
}
