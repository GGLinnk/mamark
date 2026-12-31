use mamark_core::{MAX_FONT_BYTES, MAX_INPUT_BYTES};
use mamark_request::{FRAME_HEADER_BYTES, MAX_OPTIONS_BYTES};

/// Longest frame, holding the longest options, font and image.
pub(super) const MAX_FRAME_BYTES: usize =
    FRAME_HEADER_BYTES + MAX_OPTIONS_BYTES + MAX_FONT_BYTES + MAX_INPUT_BYTES;
/// First bytes of a PNG file.
pub(super) const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";
/// Base64 writes each group of this many bytes...
pub(super) const BASE64_GROUP_BYTES: usize = 3;
/// ...as this many characters.
pub(super) const BASE64_GROUP_CHARACTERS: usize = 4;
