use super::PreviewId;
use super::preview_slot::PreviewSlot;
use crate::error::CommandError;
use mamark_core::{MaximumEdge, PreparedPreview, PreviewOptions};
use std::sync::{Arc, Mutex, MutexGuard};

/// The preview session of the application; no source file and no secret is retained.
#[derive(Clone, Default)]
pub struct PreviewState(Arc<Mutex<PreviewSlot>>);

impl PreviewState {
    /// Replace the session by one over this image.
    ///
    /// Preparation holds the lock, which bounds concurrent decodes to one.
    ///
    /// # Errors
    ///
    /// The image, the font or the edge is refused.
    pub fn prepare(
        &self,
        image: &[u8],
        font: &[u8],
        max_edge: u32,
    ) -> Result<PreviewId, CommandError> {
        let mut slot = self.lock()?;
        slot.current = None;
        let max_edge = MaximumEdge::new(max_edge)?;
        let prepared = PreparedPreview::new(image, font, max_edge)?;
        slot.last_number = slot.last_number.checked_add(1).ok_or(CommandError::SessionLimit)?;
        let id = PreviewId(slot.last_number);
        slot.current = Some((id, prepared));
        Ok(id)
    }

    /// The PNG of the session `id` with these settings.
    ///
    /// # Errors
    ///
    /// The session was replaced or closed, or the settings are refused.
    pub fn render(&self, id: PreviewId, options: &PreviewOptions) -> Result<Vec<u8>, CommandError> {
        match &mut self.lock()?.current {
            Some((current, prepared)) if *current == id => Ok(prepared.render_png(options)?),
            _ => Err(CommandError::SessionExpired),
        }
    }

    /// Drop the session `id`; a late request for a replaced session leaves the new one.
    ///
    /// # Errors
    ///
    /// The state is unavailable after a panic.
    pub fn close(&self, id: PreviewId) -> Result<(), CommandError> {
        let mut slot = self.lock()?;
        if slot.current.as_ref().is_some_and(|(current, _)| *current == id) {
            slot.current = None;
        }
        Ok(())
    }

    fn lock(&self) -> Result<MutexGuard<'_, PreviewSlot>, CommandError> {
        // A poisoned lock says only that a holder panicked, which the panic hook reported.
        self.0.lock().map_err(|_poisoned| CommandError::StateUnavailable)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_support::synthetic_png;

    fn options() -> PreviewOptions {
        let json = br#"{"label":"SYNTHETIC PREVIEW","max_edge":256}"#;
        mamark_request::preview_options(json).unwrap()
    }

    fn prepare(state: &PreviewState) -> PreviewId {
        state.prepare(&synthetic_png(), &[], 256).unwrap()
    }

    fn expired(state: &PreviewState, id: PreviewId) -> bool {
        matches!(state.render(id, &options()), Err(CommandError::SessionExpired))
    }

    #[test]
    fn a_session_renders_as_the_engine_does_until_it_is_closed() {
        let state = PreviewState::default();
        let id = prepare(&state);
        let edge = MaximumEdge::new(256).unwrap();
        let mut engine = PreparedPreview::new(&synthetic_png(), &[], edge).unwrap();
        assert_eq!(state.render(id, &options()).unwrap(), engine.render_png(&options()).unwrap());
        state.close(id).unwrap();
        assert!(expired(&state, id));
    }

    #[test]
    fn only_the_newest_session_exists_and_a_late_close_leaves_it() {
        let state = PreviewState::default();
        let previous = prepare(&state);
        let current = prepare(&state);
        assert_ne!(previous, current);
        assert!(expired(&state, previous));
        state.close(previous).unwrap();
        assert!(state.render(current, &options()).is_ok());
    }

    #[test]
    fn a_refused_preparation_drops_the_previous_image() {
        let state = PreviewState::default();
        let id = prepare(&state);
        assert!(state.prepare(b"not an image", &[], 256).is_err());
        assert!(expired(&state, id));
    }

    #[test]
    fn identifiers_are_never_reused() {
        let state = PreviewState::default();
        state.0.lock().unwrap().last_number = u32::MAX;
        let refused = state.prepare(&synthetic_png(), &[], 256);
        assert!(matches!(refused, Err(CommandError::SessionLimit)));
    }

    #[test]
    fn a_state_poisoned_by_a_panic_is_refused() {
        let state = PreviewState::default();
        let holder = state.clone();
        let panicked = std::thread::spawn(move || {
            let _slot = holder.0.lock().unwrap();
            panic!("synthetic panic while holding the preview state");
        })
        .join();
        assert!(panicked.is_err());
        assert!(matches!(state.close(PreviewId(1)), Err(CommandError::StateUnavailable)));
    }
}
