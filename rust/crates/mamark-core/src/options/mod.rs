mod appearance;
mod constants;
mod defaults;
mod error;
mod mark_options;
mod preview_options;
mod resource_limits;
mod unchecked;
mod value;
mod visible_layer;

pub use appearance::{Appearance, AppearanceSetting};
pub use constants::{
    DENSITY_RANGE, FONT_SIZE_RANGE, MAXIMUM_LABEL_CHARACTERS, OPACITY_RANGE, SECRET_KEY_BYTES,
};
pub use error::OptionsError;
pub use mark_options::MarkOptions;
pub use preview_options::PreviewOptions;
pub use resource_limits::ResourceLimits;
pub use unchecked::{UncheckedMarkOptions, UncheckedPreviewOptions};
pub use value::{Density, FontSize, InvisibleMark, Label, MaximumEdge, Opacity, SecretKey};
pub(crate) use visible_layer::VisibleLayer;
