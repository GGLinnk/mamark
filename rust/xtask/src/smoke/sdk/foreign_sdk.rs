use super::SdkError;

/// Status and copied bytes of one SDK call.
pub struct Answer {
    pub status: i32,
    pub data: Vec<u8>,
}

/// The functions of the C ABI that acceptance calls.
pub trait ForeignSdk {
    /// ABI version the library reports.
    fn abi_version(&self) -> u32;

    /// Protect an image.
    ///
    /// # Errors
    ///
    /// The result buffer breaks the ownership contract of the ABI.
    fn mark(&self, image: &[u8], options: &[u8]) -> Result<Answer, SdkError>;

    /// Render the visible layer alone.
    ///
    /// # Errors
    ///
    /// The result buffer breaks the ownership contract of the ABI.
    fn preview(&self, image: &[u8], options: &[u8]) -> Result<Answer, SdkError>;

    /// Look for the watermark of an identity.
    ///
    /// # Errors
    ///
    /// The result buffer breaks the ownership contract of the ABI.
    fn verify(&self, image: &[u8], identity: &[u8]) -> Result<Answer, SdkError>;
}
