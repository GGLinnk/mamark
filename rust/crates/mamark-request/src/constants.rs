/// Longest JSON an adapter request carries, in bytes.
pub const MAX_OPTIONS_BYTES: usize = 16 * 1024;

/// First bytes of a request frame.
pub const FRAME_MAGIC: &[u8; 4] = b"MAM1";
/// Bytes of a frame header: the magic, then the JSON and font lengths as little-endian `u32`.
pub const FRAME_HEADER_BYTES: usize = 12;
/// Version of the request encodings.
pub const TRANSPORT_VERSION: u8 = 1;
/// Request header naming the file of an export, percent-encoded.
pub const FILE_NAME_HEADER: &str = "mamark-file-name";
