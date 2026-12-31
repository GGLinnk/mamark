use mamark_request::{FILE_NAME_HEADER, FRAME_HEADER_BYTES, FRAME_MAGIC, TRANSPORT_VERSION};

use super::constants::NOTICE;

/// TypeScript of the request protocol of the native application.
pub fn protocol() -> String {
    let magic = FRAME_MAGIC.escape_ascii();
    format!(
        "{NOTICE}

/** Version of the request encodings. */
export const TRANSPORT_VERSION = {TRANSPORT_VERSION};
/** First bytes of a request frame. */
export const FRAME_MAGIC = '{magic}';
/** Bytes of a frame header: the magic, then the JSON and font lengths as little-endian `u32`. */
export const FRAME_HEADER_BYTES = {FRAME_HEADER_BYTES};
/** Request header naming the file of an export, percent-encoded. */
export const FILE_NAME_HEADER = '{FILE_NAME_HEADER}';
"
    )
}
