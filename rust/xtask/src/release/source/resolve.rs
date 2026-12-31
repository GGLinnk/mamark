use std::collections::BTreeSet;

use serde_json::Value;

use super::{
    select_artifacts::select_artifacts,
    validate_run::{has_failed, validate_run},
};
use crate::{
    environment::Environment,
    github::{GH, RepositoryName},
    process::{CommandRunner, FailureOutput, Invocation, checked_output},
    release::{
        ResolveError, SourceRun,
        constants::{ARTIFACT_PREFIX, PAGE_SIZE, RUN_ID_NUMBER},
    },
};

/// The run to promote and the run asking for it.
pub struct ResolveRequest<'inputs> {
    pub repository: &'inputs str,
    pub run_id: &'inputs str,
    pub current_run: &'inputs str,
    /// JSON `needs` context of the validation workflow, empty for a standalone release.
    pub results: &'inputs str,
}

/// Describe an approved build and its distribution artifacts.
///
/// # Errors
///
/// The input is malformed, `gh` fails, or the run or its artifacts are not publishable.
pub fn resolve(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    request: &ResolveRequest<'_>,
) -> Result<SourceRun, ResolveError> {
    RepositoryName::parse(request.repository)?;
    // Checked before any `gh` call: the text becomes part of an API endpoint.
    if !RUN_ID_NUMBER.is_match(request.run_id) {
        return Err(ResolveError::RunId);
    }
    let endpoint = format!("repos/{}/actions/runs/{}", request.repository, request.run_id);
    let run = gh_json(runner, &endpoint, false)?;
    let mut jobs = Vec::new();
    if has_failed(&run) {
        let listing = format!("{endpoint}/jobs?filter=latest&per_page={PAGE_SIZE}");
        for page in gh_pages(runner, &listing)? {
            if let Some(listed) = page.get("jobs").and_then(Value::as_array) {
                jobs.extend(listed.iter().cloned());
            }
        }
    }
    let validated = validate_run(environment, &run, &jobs, request)?;
    let pages = gh_pages(runner, &format!("{endpoint}/artifacts?per_page={PAGE_SIZE}"))?;
    let artifacts = select_artifacts(&pages, &validated)?;
    let kinds: BTreeSet<&str> = artifacts
        .iter()
        .filter_map(|artifact| artifact.name.strip_prefix(ARTIFACT_PREFIX)?.split('-').next())
        .collect();
    Ok(SourceRun {
        repository: request.repository.to_owned(),
        sha: validated.head_sha,
        run_id: validated.id.to_string(),
        run_number: validated.run_number.to_string(),
        run_attempt: validated.run_attempt.to_string(),
        suite: kinds.into_iter().collect::<Vec<_>>().join(", "),
        artifacts,
    })
}

/// The pages of a paginated endpoint.
fn gh_pages(runner: &dyn CommandRunner, endpoint: &str) -> Result<Vec<Value>, ResolveError> {
    match gh_json(runner, endpoint, true)? {
        Value::Array(pages) if pages.iter().all(Value::is_object) => Ok(pages),
        _ => Err(ResolveError::UnexpectedResponse { endpoint: endpoint.to_owned() }),
    }
}

fn gh_json(
    runner: &dyn CommandRunner,
    endpoint: &str,
    paginate: bool,
) -> Result<Value, ResolveError> {
    let mut request = Invocation::new(GH).arguments(["api", "--method", "GET", endpoint]);
    if paginate {
        request = request.arguments(["--paginate", "--slurp"]);
    }
    let output = checked_output(runner, &request, FailureOutput::Reported)?;
    serde_json::from_slice(&output)
        .map_err(|source| ResolveError::Response { endpoint: endpoint.to_owned(), source })
}

#[cfg(test)]
mod tests {
    use serde_json::json;

    use super::*;
    use crate::{
        process::ScriptedRunner,
        release::source::{
            select_artifacts::tests::artifact,
            validate_run::tests::{OWNER, commit, run_fixture},
        },
    };

    fn request(run_id: &str) -> ResolveRequest<'_> {
        ResolveRequest { repository: OWNER, run_id, current_run: "999", results: "" }
    }

    #[test]
    fn validated_metadata_comes_from_the_build_not_the_publication() {
        let pages = json!([{"artifacts": [artifact("mamark-release-web", 5)]}]);
        let answers = [run_fixture(), pages].map(|answer| answer.to_string());
        let runner = ScriptedRunner::new(answers.map(ScriptedRunner::succeeding));
        let source = resolve(&runner, &[], &request("123")).unwrap();
        assert_eq!(source.run_id, "123");
        assert_eq!(source.sha, commit());
        assert_eq!(source.run_number, "31");
        assert_eq!(source.suite, "web");
        let calls = runner.calls();
        let last = calls.last().unwrap().command_line();
        let endpoint = "repos/GGLinnk/mamark/actions/runs/123/artifacts?per_page=100";
        assert_eq!(last, ["gh", "api", "--method", "GET", endpoint, "--paginate", "--slurp"]);
    }

    #[test]
    fn invalid_input_never_calls_github() {
        let runner = ScriptedRunner::new([]);
        for run_id in ["latest", "-1", "0", "1; echo secret", "", "1\n2"] {
            let error = resolve(&runner, &[], &request(run_id)).unwrap_err();
            assert!(matches!(error, ResolveError::RunId), "{run_id:?}: {error}");
        }
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn a_failed_run_reads_its_jobs_before_it_is_judged() {
        let mut run = run_fixture();
        run["conclusion"] = json!("failure");
        let jobs = json!([
            {"jobs": [{"name": "Web tests", "status": "completed", "conclusion": "success"}]},
            {"jobs": [{"name": "Publish existing distributions", "status": "completed",
                       "conclusion": "failure"}]},
        ]);
        let pages = json!([{"artifacts": [artifact("mamark-release-web", 5)]}]);
        let answers = [run, jobs, pages].map(|answer| answer.to_string());
        let runner = ScriptedRunner::new(answers.map(ScriptedRunner::succeeding));
        resolve(&runner, &[], &request("123")).unwrap();
        assert!(runner.calls()[1].command_line()[4].ends_with("jobs?filter=latest&per_page=100"));
    }
}
