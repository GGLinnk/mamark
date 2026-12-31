/// Keystore of `signing init`, relative to the home directory.
pub const DEFAULT_KEYSTORE: [&str; 3] = [".mamark", "signing", KEYSTORE_FILE];

/// Standard Android debug identity.
pub const ALIAS: &str = "androiddebugkey";

/// Password of the store and of the key, a public convention of Android debug keys.
pub const DEBUG_PASSWORD: &str = "android";

/// `keytool` options naming the identity.
pub const IDENTITY: [&str; 4] = ["-alias", ALIAS, "-storepass", DEBUG_PASSWORD];

pub const KEYTOOL: &str = "keytool";

/// Actions secret holding the Base64 keystore.
pub const SECRET: &str = "ANDROID_DEBUG_KEYSTORE_B64";

/// Actions variable pinning the SHA-256 fingerprint of the signing certificate.
pub const PIN: &str = "ANDROID_DEBUG_CERT_SHA256";

/// Largest file accepted as a keystore holding one key.
pub const MAX_KEYSTORE_BYTES: u64 = 32 * 1024;

/// Longest Base64 text accepted from the secret.
pub const MAX_SECRET_BYTES: usize = 48 * 1024;

pub const KEYSTORE_FILE: &str = "debug.keystore";

/// Name prefix of the temporary folder a new key is generated in.
pub const GENERATION_PREFIX: &str = "mamark-key-";

/// Name prefix of the temporary folder a restored key is checked in.
pub const RESTORATION_PREFIX: &str = "mamark-signing-";

/// `keytool -genkeypair` options defining a new identity.
pub const KEY_PARAMETERS: [&str; 12] = [
    "-keyalg",
    "RSA",
    "-keysize",
    "3072",
    "-sigalg",
    "SHA256withRSA",
    "-validity",
    "10000",
    "-dname",
    "CN=Mamark Preview,OU=Development,O=Mamark",
    "-storetype",
    "JKS",
];
