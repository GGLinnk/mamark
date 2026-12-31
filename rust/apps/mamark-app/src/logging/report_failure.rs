use crate::error::CommandError;
use mamark_request::Failure;

/// Log why a command failed, at the level its cause deserves.
pub fn report_failure(command: &'static str, error: &CommandError) {
    let cause = error.diagnosis();
    if error.is_internal() {
        tracing::error!(command, cause, "command failed");
    } else {
        tracing::warn!(command, cause, "command refused");
    }
}

/// Log a request refused before any work started, and give what the interface receives.
pub fn refused(command: &'static str, error: impl Into<CommandError>) -> Failure {
    let error = error.into();
    report_failure(command, &error);
    error.failure()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::envelope;
    use crate::transport;
    use serde_json::json;
    use std::io::{self, Write};
    use std::sync::{Arc, Mutex};
    use tauri::ipc::InvokeBody;

    /// Collects what the subscriber writes.
    #[derive(Clone, Default)]
    struct Captured(Arc<Mutex<Vec<u8>>>);

    impl Write for Captured {
        fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
            self.0.lock().unwrap().extend_from_slice(bytes);
            Ok(bytes.len())
        }

        fn flush(&mut self) -> io::Result<()> {
            Ok(())
        }
    }

    fn logged(action: impl FnOnce()) -> String {
        let captured = Captured::default();
        let writer = captured.clone();
        let subscriber = tracing_subscriber::fmt().with_writer(move || writer.clone()).finish();
        tracing::subscriber::with_default(subscriber, action);
        let bytes = captured.0.lock().unwrap().clone();
        String::from_utf8(bytes).unwrap()
    }

    #[test]
    fn a_refused_request_is_logged_by_its_cause_without_label_or_key() {
        const LABEL: &str = "SYNTHETIC CONFIDENTIAL LABEL";
        const KEY: &str = "synthetic-confidential-key-0123456789";
        // Each request puts a secret where the reader of the request would quote it.
        for options in [
            json!({"label": LABEL, "key": KEY, "opacity": KEY}),
            json!({"label": LABEL, "key": KEY, KEY: LABEL}),
        ] {
            let body = InvokeBody::Raw(envelope(&options, b"not an image", &[]));
            let log = logged(|| {
                let error =
                    transport::decode::<mamark_core::UncheckedMarkOptions>(&body).err().unwrap();
                refused("mark_png_native", error);
            });
            assert!(log.contains("mark_png_native") && log.contains("Options"), "{log}");
            assert!(!log.contains(LABEL) && !log.contains(KEY), "{log}");
        }
    }

    #[test]
    fn an_engine_refusal_is_logged_by_its_code_without_label_or_key() {
        const KEY: &str = "too-short-key";
        let log = logged(|| {
            let error = mamark_request::identity(
                br#"{"label":"SYNTHETIC CONFIDENTIAL LABEL","key":"too-short-key"}"#,
            )
            .unwrap_err();
            report_failure("verify_mark_native", &error.into());
        });
        assert!(log.contains("WARN") && log.contains("KeyTooShort"), "{log}");
        assert!(!log.contains(KEY) && !log.contains("CONFIDENTIAL"), "{log}");
    }

    #[test]
    fn a_fault_of_the_application_is_logged_as_an_error() {
        let log = logged(|| report_failure("save_png", &CommandError::StateUnavailable));
        assert!(log.contains("ERROR") && log.contains("PreviewStateUnavailable"), "{log}");
    }
}
