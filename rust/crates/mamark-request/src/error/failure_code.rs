/// A cause as a caller of an adapter identifies it.
pub trait FailureCode: Copy {
    /// The stable number of the cause, unique across every set of codes.
    fn number(self) -> i32;
    /// The stable name of the cause, unique across every set of codes.
    fn name(self) -> &'static str;
}
