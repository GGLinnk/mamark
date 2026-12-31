use super::MamarkResult;
use super::constants::{PANIC_MESSAGE, STATUS_ERROR, STATUS_PANIC, STATUS_SUCCESS};
use super::last_error::record_last_error;
use crate::error::AbiError;
use mamark_request::ErrorCode;
use std::panic::{UnwindSafe, catch_unwind};

/// Turn an operation into an answer, so that no panic crosses the foreign boundary.
pub(super) fn panic_guard(
    operation: impl FnOnce() -> Result<Vec<u8>, AbiError> + UnwindSafe,
) -> MamarkResult {
    let (result, cause) = match catch_unwind(operation) {
        Ok(Ok(bytes)) => (MamarkResult::new(STATUS_SUCCESS, bytes), None),
        Ok(Err(error)) => {
            let message = error.to_string().into_bytes();
            (MamarkResult::new(STATUS_ERROR, message), Some(error.code()))
        }
        // The panic hook of the host has already reported the payload.
        Err(_) => {
            (MamarkResult::new(STATUS_PANIC, PANIC_MESSAGE.into()), Some(ErrorCode::Internal))
        }
    };
    record_last_error(cause);
    result
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::abi::{mamark_buffer_free, mamark_last_error_code};

    #[test]
    fn a_panic_is_contained_and_answered_with_status_2() {
        let mut result = panic_guard(|| panic!("synthetic panic of the guard test"));
        assert_eq!(result.status, STATUS_PANIC);
        assert_eq!(result.buffer.len, PANIC_MESSAGE.len());
        assert_eq!(mamark_last_error_code(), ErrorCode::Internal as i32);
        // SAFETY: the buffer comes from this library and is released once.
        unsafe { mamark_buffer_free(&mut result.buffer) };
    }
}
