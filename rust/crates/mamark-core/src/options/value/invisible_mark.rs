use super::SecretKey;

/// Whether an export also carries the invisible mark, and with which secret.
#[derive(Clone, Debug, Default)]
pub enum InvisibleMark {
    /// Visible layer only.
    Disabled,
    /// Asked for without a secret, as the default settings are: an export is refused.
    #[default]
    KeyMissing,
    /// Invisible mark bound to this secret.
    Keyed(SecretKey),
}
