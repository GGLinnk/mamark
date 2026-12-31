use super::constants::NO_ERROR;
use mamark_request::ErrorCode;
use std::cell::Cell;

thread_local! {
    static LAST_ERROR: Cell<i32> = const { Cell::new(NO_ERROR) };
}

/// Keep the cause of the call that ends, or forget the previous one after a success.
pub(super) fn record_last_error(cause: Option<ErrorCode>) {
    LAST_ERROR.set(cause.map_or(NO_ERROR, |code| code as i32));
}

/// Cause of the last image call of the calling thread, 0 after a success or before any call.
#[unsafe(no_mangle)]
pub extern "C" fn mamark_last_error_code() -> i32 {
    LAST_ERROR.get()
}
