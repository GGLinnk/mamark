use crate::error::CommandError;
use crate::logging::report_failure;
use mamark_request::Failure;

/// Run image work off the interface thread, log a failure and answer what the interface receives.
pub(super) async fn run_blocking<T: Send + 'static>(
    command: &'static str,
    task_failed: fn(tauri::Error) -> CommandError,
    operation: impl FnOnce() -> Result<T, CommandError> + Send + 'static,
) -> Result<T, Failure> {
    tauri::async_runtime::spawn_blocking(operation)
        .await
        .map_err(task_failed)
        .and_then(|outcome| outcome)
        .inspect(|_| tracing::debug!(command, "command completed"))
        .map_err(|error| {
            report_failure(command, &error);
            error.failure()
        })
}

#[cfg(test)]
mod tests {
    use super::*;
    use mamark_request::ApplicationErrorCode;

    #[test]
    fn a_panic_in_the_work_answers_as_a_failed_task() {
        let outcome = tauri::async_runtime::block_on(run_blocking::<()>(
            "mark_png_native",
            CommandError::ProcessingTask,
            || panic!("synthetic panic of the blocking task test"),
        ));
        let expected =
            Failure::new(ApplicationErrorCode::ProcessingTask, "Image processing task failed");
        assert_eq!(outcome, Err(expected));
    }
}
