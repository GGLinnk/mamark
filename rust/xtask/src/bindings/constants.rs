/// First line of every generated file.
pub const NOTICE: &str =
    "// Written by `cargo xtask bindings` from the Rust constants; do not edit.";
/// Generated bounds and defaults of a request, below the application.
pub const LIMITS_FILE: [&str; 4] = ["src", "lib", "options", "limits.ts"];
/// Generated numbers of the failure causes, below the application.
pub const ERROR_CODES_FILE: [&str; 5] = ["src", "lib", "engine", "error", "error-codes.ts"];
/// Generated request protocol of the native application, below the application.
pub const PROTOCOL_FILE: [&str; 5] = ["src", "lib", "platform", "native", "protocol.ts"];

/// Bytes of a kibibyte, a unit a size is written in when it is a whole number of them.
pub const KIBIBYTE: usize = 1024;
/// Bytes of a mebibyte, the larger such unit.
pub const MEBIBYTE: usize = KIBIBYTE * KIBIBYTE;
