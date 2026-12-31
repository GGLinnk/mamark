use crate::commands::run_blocking;
use crate::error::CommandError;
use crate::logging::refused;
use crate::preview_session::{PreviewId, PreviewState};
use crate::transport;
use mamark_request::Failure;
use serde::Deserialize;
use tauri::{State, ipc::Request};

/// Settings of a new session, beside its image and font.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct PrepareOptions {
    max_edge: u32,
}

/// Upload and decode an image once; later requests carry only an identifier and settings.
#[tauri::command]
pub async fn prepare_preview_native(
    request: Request<'_>,
    state: State<'_, PreviewState>,
) -> Result<PreviewId, Failure> {
    let request = transport::decode::<PrepareOptions>(request.body())
        .map_err(|error| refused("prepare_preview_native", error))?;
    let state = state.inner().clone();
    run_blocking("prepare_preview_native", CommandError::PreparationTask, move || {
        state.prepare(&request.image, &request.font, request.options.max_edge)
    })
    .await
}
