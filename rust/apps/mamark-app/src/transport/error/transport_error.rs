use mamark_request::{ApplicationErrorCode, ErrorCode, Failure, RequestError};
use serde_json::error::Category;

/// Why a request body cannot be read.
#[derive(Debug, thiserror::Error)]
pub enum TransportError {
    #[error("The request is shorter than an image request header")]
    HeaderTooShort { bytes: usize },
    #[error("The request does not begin with the magic bytes of an image request")]
    Magic,
    #[error("The request body is too large")]
    BodyTooLarge { bytes: usize, maximum: usize },
    #[error("The font of the request is too large")]
    FontTooLarge { bytes: usize, maximum: usize },
    #[error("The encoded request is too long")]
    EncodedTooLarge { characters: usize, maximum: usize },
    #[error("The decoded request is too large")]
    DecodedTooLarge { bytes: usize, maximum: usize },
    #[error("The request is shorter than its lengths announce")]
    Truncated { bytes: usize },
    #[error("The image of the request is too large")]
    ImageTooLarge { bytes: usize, maximum: usize },
    /// The options of the frame, refused as every adapter refuses them.
    #[error(transparent)]
    Request(#[from] RequestError),
    #[error("Invalid PNG export")]
    NotPng,
    #[error("Invalid image transfer envelope")]
    Envelope { category: Category },
    #[error("Unsupported image transfer version")]
    Version { version: u8 },
    #[error("Invalid image transfer limit")]
    LimitOverflow,
    #[error("Invalid image transfer encoding")]
    Encoding(#[source] base64::DecodeError),
}

impl TransportError {
    /// What the interface receives of this failure.
    pub fn failure(&self) -> Failure {
        let message = self.to_string();
        match self {
            Self::Request(error) => error.failure(),
            Self::HeaderTooShort { .. } | Self::Magic => {
                Failure::new(ApplicationErrorCode::RequestHeader, message)
            }
            Self::BodyTooLarge { .. } => {
                Failure::new(ApplicationErrorCode::RequestBodyTooLarge, message)
            }
            Self::FontTooLarge { .. } => Failure::new(ErrorCode::FontTooLarge, message),
            Self::EncodedTooLarge { .. } => {
                Failure::new(ApplicationErrorCode::EncodedRequestTooLarge, message)
            }
            Self::DecodedTooLarge { .. } => {
                Failure::new(ApplicationErrorCode::DecodedRequestTooLarge, message)
            }
            Self::Truncated { .. } => Failure::new(ApplicationErrorCode::TruncatedRequest, message),
            Self::ImageTooLarge { .. } => Failure::new(ErrorCode::ImageTooLarge, message),
            Self::NotPng => Failure::new(ApplicationErrorCode::NotPngExport, message),
            Self::Envelope { .. } => {
                Failure::new(ApplicationErrorCode::UnreadableEnvelope, message)
            }
            Self::Version { .. } => {
                Failure::new(ApplicationErrorCode::UnsupportedTransferVersion, message)
            }
            Self::LimitOverflow => {
                Failure::new(ApplicationErrorCode::TransferLimitOverflow, message)
            }
            Self::Encoding(_) => Failure::new(ApplicationErrorCode::UnreadableEncoding, message),
        }
    }

    /// What a log may say: the name in the interface, then sizes and positions.
    ///
    /// No byte of the body is part of it.
    pub fn diagnosis(&self) -> String {
        let name = self.failure().name;
        match self {
            Self::BodyTooLarge { bytes, maximum }
            | Self::FontTooLarge { bytes, maximum }
            | Self::DecodedTooLarge { bytes, maximum }
            | Self::ImageTooLarge { bytes, maximum } => {
                format!("{name}: {bytes} bytes, {maximum} allowed")
            }
            Self::EncodedTooLarge { characters, maximum } => {
                format!("{name}: {characters} characters, {maximum} allowed")
            }
            Self::HeaderTooShort { bytes } | Self::Truncated { bytes } => {
                format!("{name}: {bytes} bytes")
            }
            // Both header causes share a name, so this one is told apart by its words.
            Self::Magic => format!("{name}: wrong magic bytes"),
            Self::Envelope { category } => format!("{name}: {category:?}"),
            Self::Version { version } => format!("{name}: version {version}"),
            // Its variants hold kinds, sizes, positions and bounds only.
            Self::Request(error) => format!("{name}: {error:?}"),
            // The decoder's error holds a character of the body, so it is left out.
            Self::Encoding(_) | Self::NotPng | Self::LimitOverflow => name.to_owned(),
        }
    }
}
