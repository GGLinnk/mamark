//! WebAssembly functions of Mamark.
#![forbid(unsafe_code)]

mod bindings;
mod error;

pub use bindings::{mark_png, preview_png, verify_mark};
