use super::PreviewId;
use mamark_core::PreparedPreview;

/// The session in use and the number of the last one given.
#[derive(Default)]
pub(super) struct PreviewSlot {
    pub(super) last_number: u32,
    pub(super) current: Option<(PreviewId, PreparedPreview)>,
}
