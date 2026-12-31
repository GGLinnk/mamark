use super::proposed_file_name::proposed_file_name;
use super::run_blocking;
use crate::error::CommandError;
use crate::logging::refused;
use crate::transport;
use mamark_request::Failure;
use std::io::Write;
use tauri::ipc::Request;
use tauri_plugin_dialog::DialogExt;
use tauri_plugin_fs::{FsExt, OpenOptions};

/// Write the PNG to the destination chosen in the system dialog, and nowhere else.
///
/// `FsExt` preserves Android `content://` URIs instead of treating them as disk paths.
/// The answer is false when the dialog is dismissed.
#[tauri::command]
pub async fn save_png(app: tauri::AppHandle, request: Request<'_>) -> Result<bool, Failure> {
    let bytes =
        transport::decode_png(request.body()).map_err(|error| refused("save_png", error))?;
    let file_name = proposed_file_name(request.headers());
    run_blocking("save_png", CommandError::ExportTask, move || {
        let Some(destination) = app
            .dialog()
            .file()
            .set_file_name(file_name)
            .add_filter("PNG", &["png"])
            .blocking_save_file()
        else {
            return Ok(false);
        };
        let mut options = OpenOptions::new();
        options.write(true).create(true).truncate(true);
        let file = app.fs().open(destination, options).map_err(CommandError::OpenDestination)?;
        store(file, &bytes)?;
        tracing::info!(bytes = bytes.len(), "PNG saved");
        Ok(true)
    })
    .await
}

/// Write and flush the whole PNG.
fn store(mut destination: impl Write, bytes: &[u8]) -> Result<(), CommandError> {
    destination.write_all(bytes).map_err(CommandError::Save)?;
    destination.flush().map_err(CommandError::FinishSave)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io;

    /// A destination that accepts the bytes or not, and flushes or not.
    struct Destination {
        writes: bool,
    }

    impl Write for Destination {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            if self.writes { Ok(bytes.len()) } else { Err(io::ErrorKind::StorageFull.into()) }
        }

        fn flush(&mut self) -> io::Result<()> {
            Err(io::ErrorKind::BrokenPipe.into())
        }
    }

    #[test]
    fn a_failed_write_and_a_failed_flush_are_told_apart() {
        let message = |writes| store(Destination { writes }, b"png").unwrap_err().to_string();
        assert_eq!(message(false), "Cannot save the PNG");
        assert_eq!(message(true), "Cannot finish saving the PNG");
        let mut stored = Vec::new();
        store(&mut stored, b"png").unwrap();
        assert_eq!(stored, b"png");
    }
}
