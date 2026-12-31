use std::ptr;

/// Owned bytes.
///
/// Never copy the struct and release both copies.
#[repr(C)]
pub struct MamarkBuffer {
    /// First byte, null when there is none.
    pub data: *mut u8,
    /// Number of bytes.
    pub len: usize,
}

impl MamarkBuffer {
    /// Hand the bytes to the caller, who releases them with `mamark_buffer_free`.
    pub(super) fn from_bytes(bytes: Vec<u8>) -> Self {
        if bytes.is_empty() {
            return Self { data: ptr::null_mut(), len: 0 };
        }
        let bytes = bytes.into_boxed_slice();
        let len = bytes.len();
        Self { data: Box::into_raw(bytes).cast::<u8>(), len }
    }
}

/// Release a library-owned buffer and reset its fields.
///
/// # Safety
///
/// `buffer` is null or points to a writable struct returned by this library.
/// Its fields are unchanged, and no copy of it was released.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn mamark_buffer_free(buffer: *mut MamarkBuffer) {
    if buffer.is_null() {
        return;
    }
    // SAFETY: a valid writable struct, by this function's contract.
    let buffer = unsafe { &mut *buffer };
    if !buffer.data.is_null() {
        let allocation = ptr::slice_from_raw_parts_mut(buffer.data, buffer.len);
        // SAFETY: the allocation comes from `Box::into_raw` in `from_bytes`.
        drop(unsafe { Box::from_raw(allocation) });
    }
    buffer.data = ptr::null_mut();
    buffer.len = 0;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_released_buffer_is_reset_and_may_be_released_again() {
        let mut buffer = MamarkBuffer::from_bytes(vec![1, 2, 3]);
        assert_eq!(buffer.len, 3);
        // SAFETY: the buffer comes from this library and is reset by the first release.
        unsafe {
            mamark_buffer_free(&mut buffer);
            mamark_buffer_free(&mut buffer);
            mamark_buffer_free(ptr::null_mut());
        }
        assert!(buffer.data.is_null());
        assert_eq!(buffer.len, 0);
    }
}
