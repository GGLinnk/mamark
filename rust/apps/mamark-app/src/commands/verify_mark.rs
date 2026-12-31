use super::run_blocking;
use crate::error::CommandError;
use crate::logging::refused;
use crate::transport::{self, ImageRequest};
use mamark_core::{Verification, verify_image};
use mamark_request::Failure;
use mamark_request::Identity;
use tauri::ipc::Request;

/// Look for the mark of a label and a key in an image.
#[tauri::command]
pub async fn verify_mark_native(request: Request<'_>) -> Result<Verification, Failure> {
    let request = transport::decode::<Identity>(request.body())
        .map_err(|error| refused("verify_mark_native", error))?;
    run_blocking("verify_mark_native", CommandError::VerificationTask, move || verify_mark(request))
        .await
}

fn verify_mark(request: ImageRequest<Identity>) -> Result<Verification, CommandError> {
    let (label, key) = request.options.check()?;
    let report = verify_image(&request.image, &label, &key)?;
    tracing::info!(input_bytes = request.image.len(), detected = report.detected, "image verified");
    Ok(report)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{envelope, json_body, synthetic_png};
    use serde_json::json;
    use tauri::ipc::InvokeBody;

    const LABEL: &str = "SYNTHETIC APPLICATION";
    const KEY: &str = "synthetic-application-secret-0123456789";

    fn verify(image: &[u8], label: &str) -> Result<Verification, CommandError> {
        let body = InvokeBody::Raw(envelope(&json!({"label": label, "key": KEY}), image, &[]));
        verify_mark(transport::decode(&body)?)
    }

    #[test]
    fn only_the_marked_identity_is_detected_and_the_report_keeps_its_fields() {
        let settings = serde_json::to_vec(&json!({"label": LABEL, "key": KEY})).unwrap();
        let options = mamark_request::mark_options(&settings).unwrap();
        let marked = mamark_core::watermark_png(&synthetic_png(), &options, None).unwrap();
        assert!(verify(&marked, LABEL).unwrap().detected);
        assert!(!verify(&marked, "SOMEONE ELSE").unwrap().detected);
        let android = json_body(&envelope(&json!({"label": LABEL, "key": KEY}), &marked, &[]));
        assert!(verify_mark(transport::decode(&android).unwrap()).unwrap().detected);
        let report = serde_json::to_value(verify(&marked, LABEL).unwrap()).unwrap();
        for field in ["matching_bits", "total_bits", "matching_carriers", "carriers"] {
            assert!(report[field].is_number(), "{field}");
        }
    }

    #[test]
    fn a_refusal_discloses_neither_the_label_nor_the_key() {
        let error = verify(b"not an image", LABEL).unwrap_err();
        let text = format!("{error} {error:?}");
        assert!(!text.contains(LABEL) && !text.contains(KEY), "{text}");
    }
}
