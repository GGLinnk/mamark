//! The Android version code of a build.

mod android_override;
mod configure;
mod constants;
mod error;
mod version_code;

pub(super) use android_override::AndroidOverride;
pub use configure::write_android_config;
pub use error::{ConfigureError, VersionCodeError};
pub use version_code::VersionCode;
