use super::KeystoreError;
use crate::signing::keystore::Listing;
use crate::{
    digest::FingerprintError, filesystem::FilesystemError, github::IdentifierError,
    process::ProcessError,
};

/// Failure to store the signing identity in the repository.
#[derive(Debug, thiserror::Error)]
pub enum UploadError {
    #[error("Refusing to replace the repository's existing signing identity")]
    IdentityMismatch,
    #[error(
        "Signing secret exists without a certificate pin; verify its identity before provisioning"
    )]
    UnpinnedSecret,
    #[error("gh returned an unreadable {listing} list")]
    Listing {
        listing: Listing,
        #[source]
        source: serde_json::Error,
    },
    #[error("the pinned fingerprint of the repository is invalid")]
    Fingerprint(#[from] FingerprintError),
    #[error(transparent)]
    Repository(#[from] IdentifierError),
    #[error(transparent)]
    Keystore(#[from] KeystoreError),
    #[error(transparent)]
    Process(#[from] ProcessError),
    #[error(transparent)]
    Filesystem(#[from] FilesystemError),
}
