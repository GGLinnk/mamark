//! Events on standard error, none of which carries an image, a label, a key or a path.

mod report_failure;
mod start;

pub use report_failure::{refused, report_failure};
pub use start::start;
