use std::collections::BTreeSet;

use serde_json::{Map, Value};

use super::resolve::ResolveRequest;
use crate::{
    environment::{Environment, WORKFLOW},
    github::CommitSha,
    release::{
        SequenceField, ValidationError,
        constants::{
            BUILD_JOBS, COMPLETED, DISPATCH_EVENT, PUBLISHER_JOBS, RELEASE_BRANCH, SKIPPED,
            SUCCESS, SUPPORT_JOBS, VALIDATION_WORKFLOW, VALIDATION_WORKFLOW_PATH,
        },
    },
};

/// The fields of a workflow run that passed validation.
#[derive(Debug)]
pub struct ValidatedRun {
    pub id: u64,
    pub head_sha: String,
    pub run_number: u64,
    pub run_attempt: u64,
}

/// Check that a run of the validation workflow may provide release files.
///
/// # Arguments
///
/// `run` and `jobs` are as the Actions API answers them; `jobs` matter for a failed run only.
///
/// # Errors
///
/// The run comes from elsewhere, or a build or test job did not succeed.
pub fn validate_run(
    environment: &dyn Environment,
    run: &Value,
    jobs: &[Value],
    request: &ResolveRequest<'_>,
) -> Result<ValidatedRun, ValidationError> {
    let text = |field: &str| run.get(field).and_then(Value::as_str);
    let id = run.get("id").and_then(Value::as_u64);
    let repository = run.pointer("/repository/full_name").and_then(Value::as_str);
    let Some(id) = id.filter(|id| id.to_string() == request.run_id) else {
        return Err(ValidationError::OtherRun);
    };
    if repository != Some(request.repository) {
        return Err(ValidationError::OtherRepository);
    }
    if text("path") != Some(VALIDATION_WORKFLOW_PATH) {
        return Err(ValidationError::OtherWorkflow);
    }
    if text("head_branch") != Some(RELEASE_BRANCH) {
        return Err(ValidationError::OtherBranch);
    }
    if text("event") != Some(DISPATCH_EVENT) {
        return Err(ValidationError::NotDispatched);
    }
    let head_sha = text("head_sha").ok_or(ValidationError::MissingCommit)?;
    CommitSha::parse(head_sha)?;
    let sequence = |field: SequenceField| {
        run.get(field.api_name())
            .and_then(Value::as_u64)
            .filter(|number| *number >= 1)
            .ok_or(ValidationError::Sequence { field })
    };
    let validated = ValidatedRun {
        id,
        head_sha: head_sha.to_owned(),
        run_number: sequence(SequenceField::RunNumber)?,
        run_attempt: sequence(SequenceField::RunAttempt)?,
    };
    match (text("status"), text("conclusion")) {
        (Some(COMPLETED), Some(SUCCESS)) => return Ok(validated),
        // Publishing may fail after every build and test succeeded.
        // Retrying that network-only step must not trigger another platform build.
        _ if has_failed(run) && !jobs.is_empty() => {
            publication_alone_failed(jobs)?;
            return Ok(validated);
        }
        _ => {}
    }
    // A reusable publication job is part of the run it publishes.
    // Its caller passes every build outcome; a standalone release cannot bypass this gate.
    if request.run_id != request.current_run || text("status") != Some("in_progress") {
        return Err(ValidationError::NotSuccessful);
    }
    if environment.optional(WORKFLOW)?.as_deref() != Some(VALIDATION_WORKFLOW) {
        return Err(ValidationError::NotValidationWorkflow);
    }
    build_outcomes_succeeded(request.results)?;
    Ok(validated)
}

/// Whether the run ended in failure, the only case its jobs are needed for.
pub fn has_failed(run: &Value) -> bool {
    let text = |field: &str| run.get(field).and_then(Value::as_str);
    text("status") == Some(COMPLETED) && text("conclusion") == Some("failure")
}

fn publication_alone_failed(jobs: &[Value]) -> Result<(), ValidationError> {
    let field = |job: &Value, name: &str| job.get(name).and_then(Value::as_str).map(str::to_owned);
    let builds: Vec<&Value> = jobs
        .iter()
        .filter(|job| !field(job, "name").is_some_and(|name| PUBLISHER_JOBS.contains(&&*name)))
        .collect();
    let succeeded = |job: &&Value| field(job, "conclusion").as_deref() == Some(SUCCESS);
    if !builds.iter().any(succeeded) {
        return Err(ValidationError::NoSuccessfulBuildJob);
    }
    let finished = |job: &&Value| {
        field(job, "status").as_deref() == Some(COMPLETED)
            && matches!(field(job, "conclusion").as_deref(), Some(SUCCESS | SKIPPED))
    };
    if builds.iter().all(finished) { Ok(()) } else { Err(ValidationError::BuildJobFailed) }
}

/// Check the `needs` context the validation workflow passes to its publication job.
fn build_outcomes_succeeded(results: &str) -> Result<(), ValidationError> {
    let results = if results.is_empty() { "{}" } else { results };
    let outcomes: Value = serde_json::from_str(results).map_err(ValidationError::Results)?;
    let complete = outcomes.as_object().filter(|jobs: &&Map<String, Value>| {
        let names: BTreeSet<&str> = jobs.keys().map(String::as_str).collect();
        names == BTreeSet::from(BUILD_JOBS) && jobs.values().all(Value::is_object)
    });
    let jobs = complete.ok_or(ValidationError::IncompleteResults)?;
    let result = |name: &str| jobs.get(name)?.get("result")?.as_str();
    let acceptable = |name: &&str| matches!(result(name), Some(SUCCESS | SKIPPED));
    let succeeded = |name: &&str| result(name) == Some(SUCCESS);
    if !BUILD_JOBS.iter().all(acceptable) {
        return Err(ValidationError::ValidationJobFailed);
    }
    let mut distributing = BUILD_JOBS.iter().filter(|name| !SUPPORT_JOBS.contains(name));
    if distributing.any(succeeded) { Ok(()) } else { Err(ValidationError::NoDistributionJob) }
}

#[cfg(test)]
pub mod tests {
    use serde_json::json;

    use super::*;

    pub const OWNER: &str = "GGLinnk/mamark";

    pub fn commit() -> String {
        "a".repeat(40)
    }

    pub fn run_fixture() -> Value {
        json!({
            "id": 123, "repository": {"full_name": OWNER}, "head_sha": commit(),
            "path": ".github/workflows/ci.yml", "head_branch": "main",
            "event": "workflow_dispatch", "status": "completed", "conclusion": "success",
            "run_number": 31, "run_attempt": 2,
        })
    }

    fn changed(field: &str, value: Value) -> Value {
        let mut run = run_fixture();
        run[field] = value;
        run
    }

    fn running() -> Value {
        let mut run = changed("status", json!("in_progress"));
        run["conclusion"] = Value::Null;
        run
    }

    fn outcomes(successful: &str) -> Map<String, Value> {
        BUILD_JOBS
            .iter()
            .map(|name| {
                let result = if *name == successful { "success" } else { "skipped" };
                ((*name).to_owned(), json!({"result": result}))
            })
            .collect()
    }

    fn validate(
        run: &Value,
        current_run: &str,
        results: &str,
        workflow: &str,
        jobs: &[Value],
    ) -> Result<ValidatedRun, ValidationError> {
        let request = ResolveRequest { repository: OWNER, run_id: "123", current_run, results };
        validate_run(&[(WORKFLOW, workflow)], run, jobs, &request)
    }

    fn standalone(run: &Value, jobs: &[Value]) -> Result<ValidatedRun, ValidationError> {
        validate(run, "456", "", "Release", jobs)
    }

    #[test]
    fn a_successful_manual_build_is_accepted() {
        let validated = standalone(&run_fixture(), &[]).unwrap();
        assert_eq!((validated.id, validated.run_number, validated.run_attempt), (123, 31, 2));
    }

    #[test]
    fn another_repository_workflow_branch_or_event_is_rejected() {
        for (field, value) in [
            ("repository", json!({"full_name": "other/repo"})),
            ("id", json!(222)),
            ("path", json!(".github/workflows/other.yml")),
            ("head_branch", json!("test")),
            ("event", json!("pull_request")),
            ("head_sha", json!("main")),
        ] {
            assert!(standalone(&changed(field, value), &[]).is_err(), "{field}");
        }
    }

    #[test]
    fn an_absent_commit_is_told_apart_from_a_malformed_one() {
        let refused =
            |commit: Value| standalone(&changed("head_sha", commit), &[]).unwrap_err().to_string();
        assert_ne!(refused(Value::Null), refused(json!("main")));
    }

    #[test]
    fn a_boolean_or_a_string_is_not_a_run_number() {
        for field in ["run_number", "run_attempt"] {
            for value in [json!(true), json!("31"), json!(0), json!(-1), json!(1.5), Value::Null] {
                let error = standalone(&changed(field, value.clone()), &[]).unwrap_err();
                assert!(matches!(error, ValidationError::Sequence { .. }), "{field} {value}");
            }
        }
        assert!(standalone(&changed("id", json!("123")), &[]).is_err());
    }

    #[test]
    fn failed_cancelled_and_unfinished_runs_are_rejected() {
        for (status, conclusion) in [
            ("completed", json!("failure")),
            ("completed", json!("cancelled")),
            ("in_progress", Value::Null),
            ("queued", Value::Null),
        ] {
            let mut run = changed("status", json!(status));
            run["conclusion"] = conclusion.clone();
            assert!(standalone(&run, &[]).is_err(), "{status} {conclusion}");
        }
    }

    #[test]
    fn a_publication_failure_can_be_retried_without_rebuilding() {
        let jobs = [
            json!({"name": "Web app, PWA, WASM library and browser tests",
                   "status": "completed", "conclusion": "success"}),
            json!({"name": "Release / Publish existing distributions",
                   "status": "completed", "conclusion": "failure"}),
        ];
        standalone(&changed("conclusion", json!("failure")), &jobs).unwrap();
    }

    #[test]
    fn no_job_of_the_release_workflow_blocks_a_publication_retry() {
        let workflow = include_str!("../../../../../.github/workflows/release.yml");
        // Job names sit four spaces deep, and the run lists them under the calling job, `Release`.
        let names = workflow.lines().filter_map(|line| line.strip_prefix("    name: "));
        let mut jobs: Vec<Value> = names
            .map(|name| {
                json!({"name": format!("Release / {name}"), "status": "completed",
                       "conclusion": "failure"})
            })
            .collect();
        assert!(!jobs.is_empty());
        jobs.push(json!({"name": "Source distribution", "status": "completed",
                         "conclusion": "success"}));
        standalone(&changed("conclusion", json!("failure")), &jobs).unwrap();
    }

    #[test]
    fn failed_tests_cannot_pass_as_a_publication_failure() {
        let jobs = [
            json!({"name": "Web tests", "status": "completed", "conclusion": "failure"}),
            json!({"name": "Source distribution", "status": "completed",
                   "conclusion": "success"}),
            json!({"name": "Release / Publish existing distributions", "status": "completed",
                   "conclusion": "failure"}),
        ];
        let error = standalone(&changed("conclusion", json!("failure")), &jobs).unwrap_err();
        assert!(matches!(error, ValidationError::BuildJobFailed), "{error}");
        let publisher_only = &jobs[2..];
        let error = standalone(&changed("conclusion", json!("failure")), publisher_only);
        assert!(matches!(error.unwrap_err(), ValidationError::NoSuccessfulBuildJob));
    }

    #[test]
    fn the_current_reusable_publisher_requires_all_build_results() {
        let publish =
            |results: &str| validate(&running(), "123", results, VALIDATION_WORKFLOW, &[]);
        publish(&Value::from(outcomes("web")).to_string()).unwrap();
        for result in ["failure", "cancelled", "in_progress"] {
            // A distribution succeeded, so only the job that did not stands in the way.
            let mut invalid = outcomes("web");
            invalid.insert("rust".to_owned(), json!({"result": result}));
            let error = publish(&Value::from(invalid).to_string()).unwrap_err();
            assert!(matches!(error, ValidationError::ValidationJobFailed), "{result}: {error}");
        }
        for results in ["{}", "", "[]", "not json"] {
            assert!(publish(results).is_err(), "{results:?}");
        }
    }

    #[test]
    fn only_the_run_that_is_publishing_may_be_unfinished() {
        let results = Value::from(outcomes("web")).to_string();
        let queued = changed("status", json!("queued"));
        for (run, current_run) in [(running(), "456"), (queued, "123")] {
            let error = validate(&run, current_run, &results, VALIDATION_WORKFLOW, &[]);
            let error = error.unwrap_err();
            assert!(matches!(error, ValidationError::NotSuccessful), "{current_run}: {error}");
        }
    }

    #[test]
    fn results_that_name_another_set_of_jobs_are_incomplete() {
        let mut missing = outcomes("web");
        missing.remove("rust");
        let mut unknown = outcomes("web");
        unknown.insert("unknown".to_owned(), json!({"result": "failure"}));
        for results in [missing, unknown] {
            let results = Value::from(results).to_string();
            let error = validate(&running(), "123", &results, VALIDATION_WORKFLOW, &[]);
            let error = error.unwrap_err();
            assert!(matches!(error, ValidationError::IncompleteResults), "{results}: {error}");
        }
    }

    #[test]
    fn a_standalone_release_cannot_bypass_incomplete_validation() {
        let results = Value::from(outcomes("web")).to_string();
        let error = validate(&running(), "123", &results, "Release", &[]).unwrap_err();
        assert!(matches!(error, ValidationError::NotValidationWorkflow), "{error}");
    }

    #[test]
    fn the_frontend_alone_is_not_a_successful_distribution() {
        let results = Value::from(outcomes("native-assets")).to_string();
        let error = validate(&running(), "123", &results, VALIDATION_WORKFLOW, &[]).unwrap_err();
        assert!(matches!(error, ValidationError::NoDistributionJob), "{error}");
    }
}
