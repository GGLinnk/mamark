use std::{ffi::OsString, io};

use crate::{
    filesystem::FilesystemError,
    process::{ProcessError, Termination},
    smoke::{SdkError, SdkFunction},
};

/// A behaviour of the built CLI or SDK that acceptance refuses.
#[derive(Debug, thiserror::Error)]
pub enum SmokeError {
    #[error(
        "`mamark {}` should exit with {expected}, ended with {termination}\nstdout: {}\nstderr: {}",
        .arguments.join(std::ffi::OsStr::new(" ")).to_string_lossy(),
        String::from_utf8_lossy(.stdout),
        String::from_utf8_lossy(.stderr)
    )]
    ExitCode {
        arguments: Vec<OsString>,
        expected: i32,
        termination: Termination,
        stdout: Vec<u8>,
        stderr: Vec<u8>,
    },
    #[error("the marked file is not a PNG")]
    NotPng,
    #[error("the metadata of the source survived marking")]
    MetadataRetained,
    #[error("the source image was modified")]
    OriginalModified,
    #[error("Preview/export mismatch")]
    PreviewExportMismatch,
    #[error("Non-PNG data in binary stdout")]
    BinaryOutput,
    #[error("the reduced preview measures {found:?}, expected {expected:?}")]
    PreviewSize { found: (u32, u32), expected: (u32, u32) },
    #[error("the reduced preview is not a readable PNG")]
    PreviewImage(#[from] png::DecodingError),
    #[error("the verification report is not JSON")]
    Report(#[source] serde_json::Error),
    #[error("the verification report has no detection result")]
    NoDetectionResult,
    #[error("the watermark was not detected")]
    NotDetected,
    #[error("the verification report of the C ABI is not JSON")]
    AbiReport(#[source] serde_json::Error),
    #[error("the verification report of the C ABI has no detection result")]
    AbiNoDetectionResult,
    #[error("the C ABI did not detect the watermark")]
    AbiNotDetected,
    #[error("the watermark was detected with a wrong key")]
    DetectedWithWrongKey,
    #[error("the SDK has ABI version {found}, expected {expected}")]
    AbiVersion { found: u32, expected: u32 },
    #[error("C ABI preview/export mismatch")]
    AbiPreviewExportMismatch,
    #[error(
        "{function} returned status {status}, expected {expected}: {}",
        String::from_utf8_lossy(.answer)
    )]
    AbiStatus { function: SdkFunction, expected: i32, status: i32, answer: Vec<u8> },
    #[error("cannot create a working directory")]
    Workspace(#[source] io::Error),
    #[error(transparent)]
    Sdk(#[from] SdkError),
    #[error(transparent)]
    Process(#[from] ProcessError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
