/// Failure to read a required environment variable.
#[derive(Debug, thiserror::Error)]
pub enum EnvironmentError {
    #[error("environment variable {name} is not set")]
    Missing { name: &'static str },
    #[error("environment variable {name} is not valid Unicode")]
    NotUnicode { name: &'static str },
}
