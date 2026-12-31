use std::collections::BTreeMap;

use serde_json::Value;

use super::validate_run::ValidatedRun;
use crate::release::{
    ArtifactReference, SelectionError,
    constants::{ARTIFACT_PREFIX, DISTRIBUTION_NAME},
};

/// Distribution artifacts of a validated run from every listing page, in name order.
///
/// # Errors
///
/// An artifact is expired, ambiguous or from another build, or there is none.
pub fn select_artifacts(
    pages: &[Value],
    run: &ValidatedRun,
) -> Result<Vec<ArtifactReference>, SelectionError> {
    let mut selected = BTreeMap::new();
    let listed =
        pages.iter().filter_map(|page| page.get("artifacts").and_then(Value::as_array)).flatten();
    for item in listed {
        let name = item.get("name").and_then(Value::as_str).unwrap_or_default();
        if !name.starts_with(ARTIFACT_PREFIX) {
            continue;
        }
        let name = name.to_owned();
        if !matches!(item.get("expired"), None | Some(Value::Null | Value::Bool(false))) {
            return Err(SelectionError::Expired { name });
        }
        let Some(size) = item.get("size_in_bytes").and_then(Value::as_u64) else {
            return Err(SelectionError::UnknownSize { name });
        };
        if size == 0 {
            return Err(SelectionError::Empty { name });
        }
        if selected.contains_key(&name) {
            return Err(SelectionError::Ambiguous { name });
        }
        let Some(id) = item.get("id").and_then(Value::as_u64).filter(|id| *id >= 1) else {
            return Err(SelectionError::Identifier { name });
        };
        let build = item.pointer("/workflow_run/id").and_then(Value::as_u64);
        let commit = item.pointer("/workflow_run/head_sha").and_then(Value::as_str);
        if build != Some(run.id) {
            return Err(SelectionError::OtherBuild { name });
        }
        if commit != Some(run.head_sha.as_str()) {
            return Err(SelectionError::OtherCommit { name });
        }
        if !DISTRIBUTION_NAME.is_match(&name) {
            return Err(SelectionError::UnsafeName { name });
        }
        selected.insert(name, id);
    }
    if selected.is_empty() {
        return Err(SelectionError::NoDistribution);
    }
    Ok(selected.into_iter().map(|(name, id)| ArtifactReference { id, name }).collect())
}

#[cfg(test)]
pub mod tests {
    use serde_json::json;

    use super::*;

    const RUN: u64 = 123;

    fn validated() -> ValidatedRun {
        ValidatedRun { id: RUN, head_sha: "a".repeat(40), run_number: 31, run_attempt: 2 }
    }

    pub fn artifact(name: &str, id: u64) -> Value {
        json!({
            "id": id, "name": name, "expired": false, "size_in_bytes": 300,
            "workflow_run": {"id": RUN, "head_sha": "a".repeat(40)},
        })
    }

    fn select(artifacts: &[Value]) -> Result<Vec<ArtifactReference>, SelectionError> {
        select_artifacts(&[json!({"artifacts": artifacts})], &validated())
    }

    #[test]
    fn every_page_is_read_and_diagnostics_are_filtered_out() {
        let pages = [
            json!({"artifacts": [artifact("mamark-release-web", 5),
                                 artifact("mamark-browser-test-results", 6)]}),
            json!({"artifacts": [artifact("mamark-release-android", 7)]}),
        ];
        let selected = select_artifacts(&pages, &validated()).unwrap();
        let ids: Vec<_> = selected.iter().map(|artifact| artifact.id).collect();
        assert_eq!(ids, [7, 5]);
    }

    #[test]
    fn expired_foreign_and_empty_artifacts_fail() {
        for (field, value) in [
            ("expired", json!(true)),
            ("size_in_bytes", json!(0)),
            ("id", json!("5")),
            ("id", json!(true)),
            ("id", json!(0)),
            ("workflow_run", json!({"id": RUN, "head_sha": "b".repeat(40)})),
            ("workflow_run", json!({"id": 999, "head_sha": "a".repeat(40)})),
        ] {
            let mut item = artifact("mamark-release-web", 5);
            item[field] = value.clone();
            assert!(select(&[item]).is_err(), "{field} {value}");
        }
        assert!(matches!(select(&[]).unwrap_err(), SelectionError::NoDistribution));
        let mut item = artifact("mamark-release-web", 5);
        item.as_object_mut().unwrap().remove("size_in_bytes");
        assert!(matches!(select(&[item]).unwrap_err(), SelectionError::UnknownSize { .. }));
    }

    #[test]
    fn another_run_and_another_commit_are_told_apart() {
        let refused = |run: u64, commit: &str| {
            let mut item = artifact("mamark-release-web", 5);
            item["workflow_run"] = json!({"id": run, "head_sha": commit});
            select(&[item]).unwrap_err().to_string()
        };
        assert_ne!(refused(999, &"a".repeat(40)), refused(RUN, &"b".repeat(40)));
    }

    #[test]
    fn duplicate_artifacts_are_rejected() {
        let twice = [artifact("mamark-release-web", 5), artifact("mamark-release-web", 7)];
        assert!(matches!(select(&twice).unwrap_err(), SelectionError::Ambiguous { .. }));
    }

    #[test]
    fn a_name_that_would_leave_the_download_directory_is_refused() {
        let item = artifact("mamark-release-../escape", 5);
        assert!(matches!(select(&[item]).unwrap_err(), SelectionError::UnsafeName { .. }));
    }
}
