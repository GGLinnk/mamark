use mamark_core::{MAX_FONT_BYTES, MAX_INPUT_BYTES};
use mamark_request::MAX_OPTIONS_BYTES;

/// Which input of a call a refusal is about.
#[derive(Clone, Copy, Debug)]
pub(crate) enum InputPart {
    Image,
    Options,
    Font,
}

impl InputPart {
    /// Longest accepted input, in bytes.
    pub(crate) fn maximum(self) -> usize {
        match self {
            Self::Image => MAX_INPUT_BYTES,
            Self::Options => MAX_OPTIONS_BYTES,
            Self::Font => MAX_FONT_BYTES,
        }
    }
}
