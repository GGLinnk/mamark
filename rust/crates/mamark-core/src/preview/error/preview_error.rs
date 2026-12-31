/// A request an interactive preview session cannot serve.
#[derive(Debug, thiserror::Error)]
pub enum PreviewError {
    /// The longest edge asked of a session is outside its range.
    #[error("the session edge {value} is outside 1 to {maximum}")]
    SessionEdgeOutOfRange {
        /// Refused edge.
        value: u32,
        /// Longest accepted edge.
        maximum: u32,
    },
    /// The render asks for another edge than the one the session was prepared with.
    #[error("the render asks for edge {requested}, the session was prepared for {prepared}")]
    SessionEdgeMismatch {
        /// Edge the render asks for.
        requested: u32,
        /// Edge of the session.
        prepared: u32,
    },
}
