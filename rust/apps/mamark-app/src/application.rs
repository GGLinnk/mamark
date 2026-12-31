use crate::constants::STARTUP_FAILURE_STATUS;
use crate::preview_session::PreviewState;
use crate::{commands, logging, transport};

/// Start the application and keep it running until its window closes.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::start();
    tracing::info!(version = env!("CARGO_PKG_VERSION"), "Mamark starts");
    let outcome = tauri::Builder::default()
        .manage(PreviewState::default())
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .invoke_handler(tauri::generate_handler![
            transport::capabilities::native_transport,
            commands::mark_png::mark_png_native,
            commands::verify_mark::verify_mark_native,
            commands::save_png::save_png,
            commands::preview::prepare::prepare_preview_native,
            commands::preview::render::render_preview_native,
            commands::preview::close::close_preview_native,
        ])
        .run(tauri::generate_context!());
    if let Err(error) = outcome {
        tracing::error!(%error, "Mamark cannot start");
        std::process::exit(STARTUP_FAILURE_STATUS);
    }
}
