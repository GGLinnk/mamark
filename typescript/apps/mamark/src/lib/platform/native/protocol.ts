// Written by `cargo xtask bindings` from the Rust constants; do not edit.

/** Version of the request encodings. */
export const TRANSPORT_VERSION = 1;
/** First bytes of a request frame. */
export const FRAME_MAGIC = 'MAM1';
/** Bytes of a frame header: the magic, then the JSON and font lengths as little-endian `u32`. */
export const FRAME_HEADER_BYTES = 12;
/** Request header naming the file of an export, percent-encoded. */
export const FILE_NAME_HEADER = 'mamark-file-name';
