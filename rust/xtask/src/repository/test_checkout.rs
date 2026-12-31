use std::path::PathBuf;

/// The checkout `cargo test` runs in, which it names at run time.
pub fn this_checkout() -> PathBuf {
    let package = PathBuf::from(std::env::var_os("CARGO_MANIFEST_DIR").unwrap());
    package.parent().unwrap().parent().unwrap().to_path_buf()
}
