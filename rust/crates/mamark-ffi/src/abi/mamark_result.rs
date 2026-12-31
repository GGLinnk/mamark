use super::MamarkBuffer;

/// Answer of an image function.
///
/// Status 0: PNG or JSON; 1: error message; 2: contained panic.
#[repr(C)]
pub struct MamarkResult {
    /// What the buffer holds.
    pub status: i32,
    /// Released by the caller with `mamark_buffer_free`.
    pub buffer: MamarkBuffer,
}

impl MamarkResult {
    pub(super) fn new(status: i32, bytes: Vec<u8>) -> Self {
        Self { status, buffer: MamarkBuffer::from_bytes(bytes) }
    }
}
