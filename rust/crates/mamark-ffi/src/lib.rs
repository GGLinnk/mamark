//! C ABI version 1: explicit allocation ownership, bounded inputs and contained panics.
//!
//! Only the `abi` module holds unsafe code.
#![deny(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

mod abi;
mod error;

pub use abi::{
    MamarkBuffer, MamarkResult, mamark_abi_version, mamark_buffer_free, mamark_last_error_code,
    mamark_mark, mamark_preview, mamark_verify,
};
