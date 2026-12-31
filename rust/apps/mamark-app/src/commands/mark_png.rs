use super::run_blocking;
use crate::error::CommandError;
use crate::logging::refused;
use crate::transport::{self, ImageRequest};
use mamark_core::{MarkOptions, UncheckedMarkOptions, watermark_png};
use mamark_request::Failure;
use mamark_request::optional_font;
use tauri::ipc::{Request, Response};

/// Export the protected PNG of an image request.
#[tauri::command]
pub async fn mark_png_native(request: Request<'_>) -> Result<Response, Failure> {
    let request = transport::decode::<UncheckedMarkOptions>(request.body())
        .map_err(|error| refused("mark_png_native", error))?;
    run_blocking("mark_png_native", CommandError::ProcessingTask, move || mark_png(request))
        .await
        .map(Response::new)
}

fn mark_png(request: ImageRequest<UncheckedMarkOptions>) -> Result<Vec<u8>, CommandError> {
    let options = MarkOptions::try_from(request.options)?;
    let png = watermark_png(&request.image, &options, optional_font(&request.font))?;
    tracing::info!(input_bytes = request.image.len(), output_bytes = png.len(), "image marked");
    Ok(png)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::{envelope, json_body, synthetic_png};
    use serde_json::json;
    use tauri::ipc::InvokeBody;

    const KEY: &str = "synthetic-application-secret-0123456789";

    fn export(body: &InvokeBody) -> Result<Vec<u8>, CommandError> {
        mark_png(transport::decode(body)?)
    }

    #[test]
    fn both_transports_export_what_the_engine_does() {
        let source = synthetic_png();
        let settings = json!({"label": "SYNTHETIC APPLICATION", "key": KEY});
        let request = envelope(&settings, &source, &[]);
        let options =
            mamark_request::mark_options(&serde_json::to_vec(&settings).unwrap()).unwrap();
        let expected = watermark_png(&source, &options, None).unwrap();
        assert_eq!(export(&InvokeBody::Raw(request.clone())).unwrap(), expected);
        assert_eq!(export(&json_body(&request)).unwrap(), expected);
    }

    #[test]
    fn a_refused_export_answers_the_engine_message() {
        let request = envelope(&json!({"label": "SYNTHETIC"}), &synthetic_png(), &[]);
        let error = export(&InvokeBody::Raw(request)).unwrap_err();
        assert_eq!(error.to_string(), "the invisible mark needs a secret key");
    }
}
