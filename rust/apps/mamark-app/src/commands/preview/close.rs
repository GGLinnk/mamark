use crate::commands::run_blocking;
use crate::error::CommandError;
use crate::preview_session::{PreviewId, PreviewState};
use mamark_request::Failure;
use tauri::State;

/// Drop the image of a session.
#[tauri::command]
pub async fn close_preview_native(
    id: PreviewId,
    state: State<'_, PreviewState>,
) -> Result<(), Failure> {
    let state = state.inner().clone();
    run_blocking("close_preview_native", CommandError::CleanupTask, move || state.close(id)).await
}
