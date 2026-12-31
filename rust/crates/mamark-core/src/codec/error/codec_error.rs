/// An image that is refused, or that cannot be read or written.
#[derive(Debug, thiserror::Error)]
pub enum CodecError {
    /// The compressed input is larger than accepted.
    #[error("the input has {bytes} bytes, more than the {maximum} allowed")]
    InputTooLarge {
        /// Size of the input.
        bytes: usize,
        /// Bound it passes.
        maximum: usize,
    },
    /// The format of the input cannot be read from its first bytes.
    #[error("the input cannot be read")]
    UnreadableInput(#[source] std::io::Error),
    /// The input is neither PNG, JPEG nor WebP.
    #[error("unsupported format: only PNG, JPEG and WebP are read")]
    UnsupportedFormat,
    /// The decoder gave up on the image data.
    #[error("the image cannot be decoded")]
    Decode(#[source] image::ImageError),
    /// A side of the image is longer than the bound set for it.
    #[error("the image measures {width} x {height}, past the {maximum} pixels allowed on a side")]
    SideTooLong {
        /// Width the image declares.
        width: u32,
        /// Height the image declares.
        height: u32,
        /// Bound of each side.
        maximum: u32,
    },
    /// A side of the image is longer than a mark is drawn on, whatever the bound set.
    #[error("the image measures {width} x {height}: no mark is drawn past {maximum} pixels a side")]
    SideNotRenderable {
        /// Width the image declares.
        width: u32,
        /// Height the image declares.
        height: u32,
        /// Longest side a mark is drawn on.
        maximum: u32,
    },
    /// Decoding the image takes more memory than the bound of the decoder.
    #[error("decoding the image takes more than the {maximum} bytes allowed")]
    DecodingTooLarge {
        /// Bound of one allocation.
        maximum: u64,
        /// The refusal of the decoder, when the bound stopped it rather than the image size.
        #[source]
        source: Option<image::ImageError>,
    },
    /// The image holds more pixels than accepted.
    #[error("the image has {width} x {height} pixels, more than the {maximum} allowed")]
    TooManyPixels {
        /// Width the image declares.
        width: u32,
        /// Height the image declares.
        height: u32,
        /// Bound of their product.
        maximum: u64,
    },
    /// One side of the image is zero.
    #[error("the image has no pixel: {width} x {height}")]
    NoPixels {
        /// Width the image declares.
        width: u32,
        /// Height the image declares.
        height: u32,
    },
    /// The image cannot hold an invisible mark.
    #[error("the image has {blocks} blocks, fewer than the {minimum} of an invisible mark")]
    TooFewCarrierBlocks {
        /// Complete blocks of the image.
        blocks: u64,
        /// Blocks an invisible mark needs.
        minimum: u64,
    },
    /// The PNG cannot be written.
    #[error("the PNG cannot be encoded")]
    Encode(#[source] image::ImageError),
}
