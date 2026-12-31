/// Variable the CLI reads its secret key from.
pub const KEY_VARIABLE: &str = "MAMARK_KEY";
/// Synthetic secret key the checks mark with.
pub const KEY: &str = "synthetic-test-key-not-a-real-secret-0123456789";
/// Synthetic key that must not detect the mark.
pub const OTHER_KEY: &str = "different-secret-key-not-real-9876543210";
/// Synthetic label the checks mark with.
pub const LABEL: &str = "COPY FOR TEST COMPANY / ID CHECK ONLY";
/// Label that must not detect the mark.
pub const WRONG_LABEL: &str = "WRONG LABEL";

/// First bytes of every PNG file.
pub const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

/// Field of a verification report that states whether the mark was found.
pub const DETECTED: &str = "detected";

/// Exit code of a command of the CLI that succeeded.
pub const SUCCESS: i32 = 0;
/// Exit code of a command that failed or was refused.
pub const FAILURE: i32 = 1;
/// Exit code of a verification that does not detect the mark.
pub const NOT_DETECTED: i32 = 2;

/// Longest edge asked of a reduced preview.
pub const PREVIEW_EDGE: &str = "128";
/// Size that edge gives the 512 by 384 fixture.
pub const PREVIEW_SIZE: (u32, u32) = (128, 96);

/// ABI version of `mamark.h`, stated apart so that a changed library is refused.
pub const ABI_VERSION: u32 = 1;
/// Status of a successful call in `mamark.h`, stated apart for the same reason.
pub const STATUS_SUCCESS: i32 = 0;
/// Status of a refused or failed call in `mamark.h`, stated apart for the same reason.
pub const STATUS_ERROR: i32 = 1;

/// Opacity of the visible layer given to the C SDK.
pub const OPACITY: f64 = 0.42;
/// Density of the stamp grid given to the C SDK.
pub const DENSITY: u8 = 3;
/// Font size given to the C SDK.
pub const FONT_SIZE: u32 = 32;
/// Longest preview edge asked of the C SDK.
pub const MAX_EDGE: u32 = 1600;

/// Bytes of an SDK answer repeated in an error.
pub const ANSWER_EXCERPT_BYTES: usize = 300;
