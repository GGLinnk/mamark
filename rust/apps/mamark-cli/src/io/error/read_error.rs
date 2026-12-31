use crate::io::InputRole;

/// Why an input file or stream cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum ReadError {
    #[error("Cannot open the {role} file")]
    Open {
        role: InputRole,
        #[source]
        source: std::io::Error,
    },
    #[error("Cannot read the {role}")]
    Read {
        role: InputRole,
        #[source]
        source: std::io::Error,
    },
    #[error("The {role} is larger than {maximum} bytes")]
    TooLarge { role: InputRole, maximum: usize },
}
