/// What a decoded image is for, which decides what it has to be able to take.
#[derive(Clone, Copy, Debug)]
pub(crate) enum Purpose {
    /// Read the invisible mark.
    Verification,
    /// Draw the visible layer, then embed the invisible mark or not.
    Drawing { invisible: bool },
}

impl Purpose {
    pub(crate) fn needs_carriers(self) -> bool {
        matches!(self, Self::Verification | Self::Drawing { invisible: true })
    }

    pub(crate) fn draws(self) -> bool {
        matches!(self, Self::Drawing { .. })
    }
}
