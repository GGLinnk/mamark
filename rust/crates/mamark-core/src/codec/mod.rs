mod constants;
mod decode;
mod encode;
mod error;
mod flatten_alpha;
mod input_media_types;
mod purpose;

pub(crate) use decode::decode;
pub(crate) use encode::{encode, encode_for_display};
pub use error::CodecError;
pub(crate) use flatten_alpha::flatten_alpha;
pub use input_media_types::input_media_types;
pub(crate) use purpose::Purpose;
