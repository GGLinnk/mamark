use mamark_core::{CodecError, EngineError, FontError, OptionsError, PreviewError};

numbered_codes! {
    /// Stable number of a cause the engine or an adapter of it meets.
    ///
    /// A published number never changes its meaning.
    ErrorCode {
        /// A fault of the engine or of the adapter itself.
        Internal = 1,
        /// A null pointer stands for a non-empty input.
        NullInput = 101,
        /// The JSON of the request is too long.
        OptionsTooLarge = 102,
        /// The options of the request cannot be read.
        UnreadableOptions = 103,
        /// The answer cannot be written.
        UnwritableResult = 104,
        /// The label is blank.
        BlankLabel = 201,
        /// The label is too long.
        LabelTooLong = 202,
        /// The invisible mark has no key.
        MissingKey = 203,
        /// The key is too short.
        KeyTooShort = 204,
        /// The key is too long.
        KeyTooLong = 205,
        /// The opacity is outside its range.
        OpacityOutOfRange = 206,
        /// The density is outside its range.
        DensityOutOfRange = 207,
        /// The font size is outside its range.
        FontSizeOutOfRange = 208,
        /// A setting of the appearance is outside its range.
        AppearanceOutOfRange = 209,
        /// The preview edge is zero.
        NoPreviewEdge = 210,
        /// The preview edge is too long.
        PreviewEdgeOutOfRange = 211,
        /// The compressed image is too large.
        ImageTooLarge = 301,
        /// The format of the image cannot be read.
        UnreadableImage = 302,
        /// The image is neither PNG, JPEG nor WebP.
        UnsupportedFormat = 303,
        /// The image cannot be decoded.
        DamagedImage = 304,
        /// The image has too many pixels.
        TooManyPixels = 305,
        /// The image has no pixel.
        NoPixels = 306,
        /// The image cannot hold an invisible mark.
        ImageTooSmall = 307,
        /// The PNG cannot be written.
        UnwritableImage = 308,
        /// A side of the image passes its bound.
        SideTooLong = 309,
        /// Decoding the image takes more memory than allowed.
        DecodingTooLarge = 310,
        /// A side of the image is longer than a mark is drawn on.
        SideNotRenderable = 311,
        /// The font is too large.
        FontTooLarge = 401,
        /// The font cannot be read.
        InvalidFont = 402,
        /// The edge of a preview session is too long.
        SessionEdgeOutOfRange = 501,
        /// A render asks for another edge than its session.
        SessionEdgeMismatch = 502,
    }
}

impl From<&OptionsError> for ErrorCode {
    fn from(error: &OptionsError) -> Self {
        match error {
            OptionsError::BlankLabel => Self::BlankLabel,
            OptionsError::LabelTooLong { .. } => Self::LabelTooLong,
            OptionsError::MissingKey => Self::MissingKey,
            OptionsError::KeyTooShort { .. } => Self::KeyTooShort,
            OptionsError::KeyTooLong { .. } => Self::KeyTooLong,
            OptionsError::OpacityOutOfRange { .. } => Self::OpacityOutOfRange,
            OptionsError::DensityOutOfRange { .. } => Self::DensityOutOfRange,
            OptionsError::FontSizeOutOfRange { .. } => Self::FontSizeOutOfRange,
            OptionsError::AppearanceOutOfRange { .. } => Self::AppearanceOutOfRange,
            OptionsError::NoPreviewEdge => Self::NoPreviewEdge,
            OptionsError::PreviewEdgeOutOfRange { .. } => Self::PreviewEdgeOutOfRange,
        }
    }
}

impl From<&EngineError> for ErrorCode {
    fn from(error: &EngineError) -> Self {
        match error {
            EngineError::Options(error) => Self::from(error),
            EngineError::Codec(error) => match error {
                CodecError::InputTooLarge { .. } => Self::ImageTooLarge,
                CodecError::UnreadableInput(_) => Self::UnreadableImage,
                CodecError::UnsupportedFormat => Self::UnsupportedFormat,
                CodecError::Decode(_) => Self::DamagedImage,
                CodecError::TooManyPixels { .. } => Self::TooManyPixels,
                CodecError::NoPixels { .. } => Self::NoPixels,
                CodecError::TooFewCarrierBlocks { .. } => Self::ImageTooSmall,
                CodecError::Encode(_) => Self::UnwritableImage,
                CodecError::SideTooLong { .. } => Self::SideTooLong,
                CodecError::DecodingTooLarge { .. } => Self::DecodingTooLarge,
                CodecError::SideNotRenderable { .. } => Self::SideNotRenderable,
            },
            EngineError::Font(error) => match error {
                FontError::TooLarge { .. } => Self::FontTooLarge,
                FontError::Invalid(_) => Self::InvalidFont,
            },
            EngineError::Preview(error) => match error {
                PreviewError::SessionEdgeOutOfRange { .. } => Self::SessionEdgeOutOfRange,
                PreviewError::SessionEdgeMismatch { .. } => Self::SessionEdgeMismatch,
            },
        }
    }
}
