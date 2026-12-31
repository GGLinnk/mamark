use std::path::PathBuf;

use crate::smoke::SdkFunction;

/// Failure to use the C SDK.
#[derive(Debug, thiserror::Error)]
pub enum SdkError {
    #[error("cannot load {}", path.display())]
    Load {
        path: PathBuf,
        #[source]
        source: libloading::Error,
    },
    #[error("the SDK has no function {function}")]
    Symbol {
        function: SdkFunction,
        #[source]
        source: libloading::Error,
    },
    #[error("the SDK returned a null buffer of {length} bytes")]
    NullBuffer { length: usize },
    #[error("releasing a buffer did not reset it")]
    NotReset,
}
