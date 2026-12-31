//! Where the mamark repository keeps what the tool reads, and what its builds are named.

mod build_directory;
mod checkout;
mod constants;
mod error;
mod layout;
#[cfg(test)]
mod test_checkout;

pub use build_directory::build_directory;
pub use checkout::containing_checkout;
pub use constants::{LICENSE, PROFILES, SDK_LIBRARY, WASM_IGNORE_FILE};
pub use error::BuildDirectoryError;
pub use layout::{
    application, build_outputs, license, release_outputs, sdk_header, site, wasm_library,
};
#[cfg(test)]
pub use test_checkout::this_checkout;
