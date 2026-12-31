use serde::{Deserialize, Serialize};

/// Identifier of a preview session, a number in JSON.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(transparent)]
pub struct PreviewId(pub(super) u32);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn crosses_the_interface_as_a_plain_number() {
        assert_eq!(serde_json::to_value(PreviewId(7)).unwrap(), serde_json::json!(7));
        assert_eq!(serde_json::from_str::<PreviewId>("7").unwrap(), PreviewId(7));
    }
}
