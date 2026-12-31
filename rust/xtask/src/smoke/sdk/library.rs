//! Run-time loading of the C SDK, as a foreign program uses it.
//!
//! The only unsafe code of the tool: calling a C ABI from a loaded library has no safe form.
//! The layouts and signatures mirror `rust/crates/mamark-ffi/include/mamark.h`.
#![allow(unsafe_code)]

use std::{path::Path, slice};

use libloading::Library;

use super::{
    SdkError, SdkFunction,
    foreign_sdk::{Answer, ForeignSdk},
};

/// `MamarkBuffer` of `mamark.h`.
#[repr(C)]
struct Buffer {
    data: *mut u8,
    len: usize,
}

/// `MamarkResult` of `mamark.h`.
#[repr(C)]
struct CallResult {
    status: i32,
    buffer: Buffer,
}

type AbiVersion = unsafe extern "C" fn() -> u32;
type ImageOperation =
    unsafe extern "C" fn(*const u8, usize, *const u8, usize, *const u8, usize) -> CallResult;
type IdentityOperation = unsafe extern "C" fn(*const u8, usize, *const u8, usize) -> CallResult;
type Release = unsafe extern "C" fn(*mut Buffer);

/// The loaded SDK.
pub struct SdkLibrary {
    abi_version: AbiVersion,
    mark: ImageOperation,
    preview: ImageOperation,
    verify: IdentityOperation,
    release: Release,
    /// Keeps the functions above mapped.
    _library: Library,
}

impl SdkLibrary {
    /// Load the SDK built from this checkout.
    ///
    /// # Errors
    ///
    /// The library cannot be loaded or lacks a function of the ABI.
    pub fn load(path: &Path) -> Result<Self, SdkError> {
        // SAFETY: loading runs the initializers of the library, built from this checkout.
        let library = unsafe { Library::new(path) }
            .map_err(|source| SdkError::Load { path: path.to_path_buf(), source })?;
        // SAFETY: each type below is the declaration of that function in `mamark.h`.
        unsafe {
            Ok(Self {
                abi_version: symbol(&library, SdkFunction::AbiVersion)?,
                mark: symbol(&library, SdkFunction::Mark)?,
                preview: symbol(&library, SdkFunction::Preview)?,
                verify: symbol(&library, SdkFunction::Verify)?,
                release: symbol(&library, SdkFunction::BufferFree)?,
                _library: library,
            })
        }
    }

    /// Call an image operation with the built-in font.
    fn render(
        &self,
        operation: ImageOperation,
        image: &[u8],
        options: &[u8],
    ) -> Result<Answer, SdkError> {
        let font: &[u8] = &[];
        // SAFETY: the three slices stay readable and unmodified during the call.
        let result = unsafe {
            operation(
                image.as_ptr(),
                image.len(),
                options.as_ptr(),
                options.len(),
                font.as_ptr(),
                font.len(),
            )
        };
        collect_answer(result, self.release)
    }
}

impl ForeignSdk for SdkLibrary {
    fn abi_version(&self) -> u32 {
        // SAFETY: the function takes and owns nothing.
        unsafe { (self.abi_version)() }
    }

    fn mark(&self, image: &[u8], options: &[u8]) -> Result<Answer, SdkError> {
        self.render(self.mark, image, options)
    }

    fn preview(&self, image: &[u8], options: &[u8]) -> Result<Answer, SdkError> {
        self.render(self.preview, image, options)
    }

    fn verify(&self, image: &[u8], identity: &[u8]) -> Result<Answer, SdkError> {
        // SAFETY: both slices stay readable and unmodified during the call.
        let result = unsafe {
            (self.verify)(image.as_ptr(), image.len(), identity.as_ptr(), identity.len())
        };
        collect_answer(result, self.release)
    }
}

/// Copy a result, then release its buffer twice, the second release being documented as safe.
///
/// `release` is `mamark_buffer_free` of the library that returned the result.
fn collect_answer(mut result: CallResult, release: Release) -> Result<Answer, SdkError> {
    let length = result.buffer.len;
    let data = if length == 0 {
        Vec::new()
    } else if result.buffer.data.is_null() {
        return Err(SdkError::NullBuffer { length });
    } else {
        // SAFETY: the library owns `length` readable bytes there until the release below.
        unsafe { slice::from_raw_parts(result.buffer.data, length) }.to_vec()
    };
    // SAFETY: the buffer is the unmodified one the library returned.
    unsafe { release(&mut result.buffer) };
    if !result.buffer.data.is_null() || result.buffer.len != 0 {
        return Err(SdkError::NotReset);
    }
    // SAFETY: the ABI allows releasing a buffer it has reset.
    unsafe { release(&mut result.buffer) };
    Ok(Answer { status: result.status, data })
}

/// Copy one function pointer out of the loaded library.
///
/// # Safety
///
/// `T` is the function pointer type of the named function.
unsafe fn symbol<T: Copy>(library: &Library, function: SdkFunction) -> Result<T, SdkError> {
    // SAFETY: the caller states the type of the symbol.
    let symbol = unsafe { library.get::<T>(function.symbol().as_bytes()) };
    symbol.map(|symbol| *symbol).map_err(|source| SdkError::Symbol { function, source })
}

#[cfg(test)]
mod tests {
    use super::*;

    unsafe extern "C" fn resets(buffer: *mut Buffer) {
        // SAFETY: the test passes a writable buffer.
        unsafe {
            (*buffer).data = std::ptr::null_mut();
            (*buffer).len = 0;
        }
    }

    unsafe extern "C" fn keeps(_buffer: *mut Buffer) {}

    fn result(bytes: &mut [u8]) -> CallResult {
        CallResult { status: 1, buffer: Buffer { data: bytes.as_mut_ptr(), len: bytes.len() } }
    }

    #[test]
    fn a_result_is_copied_and_its_buffer_must_come_back_reset() {
        let mut bytes = *b"answer";
        let answer = collect_answer(result(&mut bytes), resets).unwrap();
        assert_eq!((answer.status, answer.data.as_slice()), (1, b"answer".as_slice()));
        let kept = collect_answer(result(&mut bytes), keeps);
        assert!(matches!(kept, Err(SdkError::NotReset)));
    }

    #[test]
    fn a_length_without_a_buffer_is_refused() {
        let null = CallResult { status: 0, buffer: Buffer { data: std::ptr::null_mut(), len: 3 } };
        let refused = collect_answer(null, resets);
        assert!(matches!(refused, Err(SdkError::NullBuffer { length: 3 })));
    }
}
