/// Version of the C contract, independent of the product version.
pub(super) const ABI_VERSION: u32 = 1;
/// Error code of a call that succeeded.
pub(super) const NO_ERROR: i32 = 0;
/// The buffer holds the PNG or the JSON asked for.
pub(super) const STATUS_SUCCESS: i32 = 0;
/// The buffer holds a UTF-8 error message.
pub(super) const STATUS_ERROR: i32 = 1;
/// A panic was contained.
pub(super) const STATUS_PANIC: i32 = 2;
/// Message of a contained panic.
pub(super) const PANIC_MESSAGE: &str = "Internal processing error";
