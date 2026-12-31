//! Where each stamp of the visible layer goes.
mod crossing_lines;
mod grid;
mod layer;
mod uniform;
mod varied;

pub(super) use crossing_lines::crossing_lines;
pub(super) use uniform::draw_uniform;
pub(super) use varied::draw_varied;
