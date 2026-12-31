use super::constants::ABI_VERSION;

/// ABI version, independent of application versions.
#[unsafe(no_mangle)]
pub extern "C" fn mamark_abi_version() -> u32 {
    ABI_VERSION
}
