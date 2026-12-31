use std::path::Path;

use serde_json::{Value, json};

use super::{
    SdkFunction,
    foreign_sdk::{Answer, ForeignSdk},
    library::SdkLibrary,
};
use crate::{
    filesystem::resolve,
    repository::SDK_LIBRARY,
    smoke::{
        SmokeError,
        constants::{
            ABI_VERSION, ANSWER_EXCERPT_BYTES, DENSITY, DETECTED, FONT_SIZE, MAX_EDGE, OPACITY,
            STATUS_ERROR, STATUS_SUCCESS,
        },
    },
};

/// Exercise mark, preview and verify of the C SDK found in a directory.
///
/// # Errors
///
/// The library cannot be loaded, or behaves otherwise than its header states.
pub fn sdk_checks(
    directory: &Path,
    source: &[u8],
    key: &str,
    label: &str,
) -> Result<(), SmokeError> {
    let path = resolve(&directory.join(libloading::library_filename(SDK_LIBRARY)))?;
    check_sdk(&SdkLibrary::load(&path)?, source, key, label)
}

fn check_sdk(
    sdk: &dyn ForeignSdk,
    source: &[u8],
    key: &str,
    label: &str,
) -> Result<(), SmokeError> {
    let version = sdk.abi_version();
    if version != ABI_VERSION {
        return Err(SmokeError::AbiVersion { found: version, expected: ABI_VERSION });
    }
    let visible = |extra: Value| {
        let mut options = json!({
            "label": label, "opacity": OPACITY, "density": DENSITY,
            "font_size": FONT_SIZE, "crossed": true,
        });
        if let (Value::Object(options), Value::Object(extra)) = (&mut options, extra) {
            options.extend(extra);
        }
        options.to_string().into_bytes()
    };
    let identity = |key: &str| json!({"label": label, "key": key}).to_string().into_bytes();

    let preview = sdk.preview(source, &visible(json!({"max_edge": MAX_EDGE})))?;
    let preview = require_status(SdkFunction::Preview, preview, STATUS_SUCCESS)?;
    let export = sdk.mark(source, &visible(json!({"key": "", "invisible": false})))?;
    let export = require_status(SdkFunction::Mark, export, STATUS_SUCCESS)?;
    if preview != export {
        return Err(SmokeError::AbiPreviewExportMismatch);
    }
    let marked = sdk.mark(source, &visible(json!({"key": key, "invisible": true})))?;
    let marked = require_status(SdkFunction::Mark, marked, STATUS_SUCCESS)?;
    let detected = |key: &str| -> Result<bool, SmokeError> {
        let answer = sdk.verify(&marked, &identity(key))?;
        let answer = require_status(SdkFunction::Verify, answer, STATUS_SUCCESS)?;
        let report: Value = serde_json::from_slice(&answer).map_err(SmokeError::AbiReport)?;
        report[DETECTED].as_bool().ok_or(SmokeError::AbiNoDetectionResult)
    };
    if !detected(key)? {
        return Err(SmokeError::AbiNotDetected);
    }
    if detected(&format!("{key}wrong"))? {
        return Err(SmokeError::DetectedWithWrongKey);
    }
    // Preview accepts no secret.
    let refused = sdk.preview(source, &visible(json!({"key": key})))?;
    require_status(SdkFunction::Preview, refused, STATUS_ERROR)?;
    Ok(())
}

/// Bytes of an answer that carries the expected status.
fn require_status(
    function: SdkFunction,
    answer: Answer,
    expected: i32,
) -> Result<Vec<u8>, SmokeError> {
    if answer.status == expected {
        return Ok(answer.data);
    }
    let excerpt = &answer.data[..answer.data.len().min(ANSWER_EXCERPT_BYTES)];
    Err(SmokeError::AbiStatus {
        function,
        expected,
        status: answer.status,
        answer: excerpt.to_vec(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::smoke::SdkError;

    /// The one way a stand-in SDK strays from the contract.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Fault {
        None,
        OtherVersion,
        FailsToMark,
        ExportDiffers,
        NeverDetects,
        AnswersNoReport,
        AnswersNoResult,
        AlwaysDetects,
        PreviewTakesAKey,
    }

    /// A stand-in whose images are the options they were rendered with.
    struct FakeSdk(Fault);

    fn answer(status: i32, data: impl Into<Vec<u8>>) -> Result<Answer, SdkError> {
        Ok(Answer { status, data: data.into() })
    }

    fn options(bytes: &[u8]) -> Value {
        serde_json::from_slice(bytes).unwrap()
    }

    impl ForeignSdk for FakeSdk {
        fn abi_version(&self) -> u32 {
            if self.0 == Fault::OtherVersion { ABI_VERSION + 1 } else { ABI_VERSION }
        }

        fn mark(&self, _image: &[u8], bytes: &[u8]) -> Result<Answer, SdkError> {
            if self.0 == Fault::FailsToMark {
                return answer(STATUS_ERROR, "cannot mark");
            }
            let options = options(bytes);
            if options["invisible"] == true {
                answer(STATUS_SUCCESS, options["key"].as_str().unwrap())
            } else if self.0 == Fault::ExportDiffers {
                answer(STATUS_SUCCESS, "another image")
            } else {
                answer(STATUS_SUCCESS, "visible")
            }
        }

        fn preview(&self, _image: &[u8], bytes: &[u8]) -> Result<Answer, SdkError> {
            let takes_key = self.0 == Fault::PreviewTakesAKey;
            if options(bytes).get("key").is_some() && !takes_key {
                return answer(STATUS_ERROR, "Invalid options");
            }
            answer(STATUS_SUCCESS, "visible")
        }

        fn verify(&self, image: &[u8], identity: &[u8]) -> Result<Answer, SdkError> {
            let detected = match self.0 {
                Fault::NeverDetects => false,
                Fault::AlwaysDetects => true,
                _ => options(identity)["key"].as_str().unwrap().as_bytes() == image,
            };
            if self.0 == Fault::AnswersNoReport {
                return answer(STATUS_SUCCESS, "not a report");
            }
            if self.0 == Fault::AnswersNoResult {
                return answer(STATUS_SUCCESS, "{}");
            }
            answer(STATUS_SUCCESS, json!({ "detected": detected }).to_string())
        }
    }

    fn check(fault: Fault) -> Result<(), SmokeError> {
        check_sdk(&FakeSdk(fault), b"source", "secret", "label")
    }

    #[test]
    fn a_conforming_sdk_passes_and_every_fault_is_refused() {
        check(Fault::None).unwrap();
        let refused = |fault| check(fault).unwrap_err();
        assert!(matches!(refused(Fault::OtherVersion), SmokeError::AbiVersion { .. }));
        assert!(matches!(
            refused(Fault::FailsToMark),
            SmokeError::AbiStatus { function: SdkFunction::Mark, .. }
        ));
        assert!(matches!(refused(Fault::ExportDiffers), SmokeError::AbiPreviewExportMismatch));
        // The command line has the same checks, so each message names the C ABI.
        for fault in [Fault::NeverDetects, Fault::AnswersNoReport, Fault::AnswersNoResult] {
            let message = refused(fault).to_string();
            assert!(message.contains("C ABI"), "{fault:?}: {message}");
        }
        assert!(matches!(refused(Fault::AnswersNoResult), SmokeError::AbiNoDetectionResult));
        assert!(matches!(refused(Fault::AlwaysDetects), SmokeError::DetectedWithWrongKey));
        assert!(matches!(
            refused(Fault::PreviewTakesAKey),
            SmokeError::AbiStatus { function: SdkFunction::Preview, .. }
        ));
    }
}
