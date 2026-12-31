use serde::{Deserialize, Serialize};

/// The part of a Tauri configuration that gives an Android build its version code.
#[derive(Serialize, Deserialize)]
pub struct AndroidOverride {
    pub bundle: Bundle,
}

/// The `bundle` table of the configuration.
#[derive(Serialize, Deserialize)]
pub struct Bundle {
    pub android: Android,
}

/// The `bundle.android` table of the configuration.
#[derive(Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Android {
    pub version_code: u64,
    #[serde(default)]
    pub auto_increment_version_code: bool,
}
