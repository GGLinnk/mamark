/// Identifier of the secret key argument.
pub(super) const KEY_ARGUMENT: &str = "key";
/// Variable of the secret key.
pub(super) const KEY_VARIABLE: &str = "MAMARK_KEY";
/// Exit status of a command line the parser refuses, the one of any failed command.
///
/// Status 2 is kept for a verification that does not detect the mark.
pub(super) const REFUSED_STATUS: i32 = 1;
