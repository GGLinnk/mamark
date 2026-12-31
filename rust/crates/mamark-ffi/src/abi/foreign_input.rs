use crate::error::{AbiError, InputPart};
use std::slice;

/// Borrow an input of the caller after checking its length and its pointer.
///
/// # Safety
///
/// A non-null `data` references `len` readable bytes that nothing mutates during `'a`.
pub(super) unsafe fn foreign_input<'a>(
    data: *const u8,
    len: usize,
    part: InputPart,
) -> Result<&'a [u8], AbiError> {
    let maximum = part.maximum();
    if len > maximum || len > isize::MAX as usize {
        return Err(AbiError::InputTooLarge { part, bytes: len, maximum });
    }
    if len == 0 {
        return Ok(&[]);
    }
    if data.is_null() {
        return Err(AbiError::NullInput { part });
    }
    // SAFETY: the allocation is valid by this function's contract, and `len` fits a slice.
    Ok(unsafe { slice::from_raw_parts(data, len) })
}
