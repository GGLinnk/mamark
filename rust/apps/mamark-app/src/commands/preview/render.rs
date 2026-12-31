use crate::commands::run_blocking;
use crate::error::CommandError;
use crate::logging::refused;
use crate::preview_session::{PreviewId, PreviewState};
use mamark_core::{PreviewOptions, UncheckedPreviewOptions};
use mamark_request::Failure;
use tauri::{State, ipc::Response};

/// Draw new settings on the image of a session.
#[tauri::command]
pub async fn render_preview_native(
    id: PreviewId,
    options: UncheckedPreviewOptions,
    state: State<'_, PreviewState>,
) -> Result<Response, Failure> {
    // Checked here: a refusal by the argument decoder of Tauri has no code.
    let options = PreviewOptions::try_from(options)
        .map_err(|error| refused("render_preview_native", error))?;
    let state = state.inner().clone();
    run_blocking("render_preview_native", CommandError::RenderingTask, move || {
        state.render(id, &options)
    })
    .await
    .map(Response::new)
}
