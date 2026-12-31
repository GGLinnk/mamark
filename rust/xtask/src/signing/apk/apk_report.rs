use serde::Serialize;

use super::abi::Abi;
use crate::digest::Sha256Digest;

/// What the Android SDK reports about a verified APK.
#[derive(Debug, Serialize)]
pub struct ApkReport {
    pub application_id: &'static str,
    pub version_code: u64,
    pub version_name: String,
    pub abis: Vec<Abi>,
    pub certificate_sha256: Sha256Digest,
}
