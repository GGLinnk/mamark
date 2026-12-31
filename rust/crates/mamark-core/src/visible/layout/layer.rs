use super::grid::StampCell;
use crate::visible::constants::CROSSING_PERIOD;

/// Stamp drawn at a cell; the discriminant enters the seeded layout digest.
#[derive(Clone, Copy)]
pub(super) enum StampLayer {
    Main = 0,
    Crossing = 1,
}

impl StampLayer {
    /// Layers of one cell, in drawing order.
    pub(super) fn of_cell(cell: StampCell, crossed: bool) -> &'static [Self] {
        if crossed && (cell.row + cell.column).is_multiple_of(CROSSING_PERIOD) {
            &[Self::Main, Self::Crossing]
        } else {
            &[Self::Main]
        }
    }
}
