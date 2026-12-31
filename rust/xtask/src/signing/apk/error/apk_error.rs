use std::{num::ParseIntError, str::Utf8Error};

use super::SignerError;
use crate::process::ProcessError;

/// An APK that must not be published.
#[derive(Debug, thiserror::Error)]
pub enum ApkError {
    #[error("Unreadable signature: {apk}")]
    Signer {
        apk: String,
        #[source]
        source: SignerError,
    },
    #[error("Unexpected signing certificate: {apk}")]
    UnexpectedCertificate { apk: String },
    #[error("No Android package description: {apk}")]
    NoPackage { apk: String },
    #[error("Incorrect Android package identity {found}: {apk}")]
    ApplicationId { apk: String, found: String },
    #[error("Incorrect Android versionCode {found}, expected {expected}: {apk}")]
    VersionCode { apk: String, found: u64, expected: u64 },
    #[error("Unreadable Android versionCode: {apk}")]
    UnreadableVersionCode {
        apk: String,
        #[source]
        source: ParseIntError,
    },
    #[error("No native architecture: {apk}")]
    NoArchitecture { apk: String },
    #[error("Unexpected APK architecture {architecture}: {apk}")]
    UnsupportedArchitecture { apk: String, architecture: String },
    #[error("{tool} did not answer in UTF-8")]
    Encoding {
        tool: String,
        #[source]
        source: Utf8Error,
    },
    #[error(transparent)]
    Process(#[from] ProcessError),
}
