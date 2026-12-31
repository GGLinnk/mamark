use crate::release::SourceRun;

/// The build a publication takes its files from.
pub enum Origin<'inputs> {
    /// An approved earlier run, whose record states the downloads it offers.
    Approved(&'inputs SourceRun),
    /// The running workflow, publishing its own build with these downloads.
    Current { suite: &'inputs str },
}
