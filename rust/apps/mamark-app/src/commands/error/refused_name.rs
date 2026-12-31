/// Why the file name a request proposes is not used.
///
/// No variant holds the name, which can name a document.
#[derive(Debug, thiserror::Error)]
pub(crate) enum RefusedName {
    #[error("the name is not UTF-8 once percent-decoded")]
    Encoding(#[source] std::str::Utf8Error),
    #[error("the name has {bytes} bytes, more than the {maximum} allowed")]
    TooLong { bytes: usize, maximum: usize },
    #[error("the name does not end with the PNG suffix")]
    NotPng,
    #[error("the name is the suffix alone")]
    SuffixAlone,
    #[error("the name holds a folder separator")]
    Separator,
    #[error("the name holds a control character")]
    ControlCharacter,
    #[error("the name holds a character a file system refuses")]
    ReservedCharacter,
}
