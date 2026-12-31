/// Failure to watch for interruptions.
#[derive(Debug, thiserror::Error)]
pub enum InterruptionError {
    #[error("cannot catch Ctrl-C, so a staged key could be left behind")]
    Install(#[source] ctrlc::Error),
}
