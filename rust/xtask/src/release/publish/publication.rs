use std::{collections::BTreeSet, path::Path};

use super::{Origin, collect::collect};
use crate::{
    environment::{COMMIT, Environment, REPOSITORY, RUN_ATTEMPT, RUN_ID, RUN_NUMBER},
    filesystem::{read_directory, write},
    github::{CommitSha, GH, RepositoryName, is_decimal},
    process::{CommandRunner, FailureOutput, Invocation, checked_output},
    release::{PublishError, SequenceField, SourceRun, constants::NOTES_FILE},
};

/// Where the built files are and which approved run they come from.
pub struct PublishRequest<'inputs> {
    /// Directory holding one folder per downloaded artifact.
    pub artifacts: &'inputs Path,
    /// Empty directory receiving the release files.
    pub output: &'inputs Path,
    pub origin: Origin<'inputs>,
}

/// What a publication created.
#[derive(Debug)]
pub struct Publication {
    pub tag: String,
    pub files: usize,
}

/// The build whose files are published.
struct Build {
    repository: String,
    commit: String,
    run_id: String,
    run_number: String,
    run_attempt: String,
    suite: String,
}

/// Create a prerelease from built files; `gh` fails on an existing release rather than replace it.
///
/// # Errors
///
/// The downloads differ from the approved build, a file is unpublishable, or `gh` fails.
pub fn publish(
    runner: &dyn CommandRunner,
    environment: &dyn Environment,
    request: &PublishRequest<'_>,
) -> Result<Publication, PublishError> {
    let build = match request.origin {
        Origin::Approved(source) => approved(environment, request.artifacts, source)?,
        Origin::Current { suite } => Build {
            commit: environment.required(COMMIT)?,
            repository: environment.required(REPOSITORY)?,
            run_id: environment.required(RUN_ID)?,
            run_number: environment.required(RUN_NUMBER)?,
            run_attempt: environment.required(RUN_ATTEMPT)?,
            suite: suite.to_owned(),
        },
    };
    let repository = RepositoryName::parse(&build.repository)?;
    let counters = [
        (SequenceField::RunNumber, &build.run_number),
        (SequenceField::RunAttempt, &build.run_attempt),
    ];
    for (field, value) in counters {
        if !is_decimal(value) {
            return Err(PublishError::Sequence { field });
        }
    }
    let files =
        collect(request.artifacts, request.output, &build.commit, &build.run_id, &build.suite)?;
    let commit = CommitSha::parse(&build.commit)?;
    let Build { run_number, run_attempt, run_id, suite, .. } = &build;
    let tag = format!("preview-{run_number}.{run_attempt}-{}", commit.tag_digits());
    let notes = request.output.parent().unwrap_or(Path::new("")).join(NOTES_FILE);
    write(
        &notes,
        format!(
            "Mamark preview built from `{commit}`.\n\nAvailable downloads: **{suite}**.\n\n\
             Android APKs are debug builds. iOS bundles run only in a simulator.\n\
             The web archive currently requires hosting; standalone HTML is not included.\n\
             Desktop signing and notarization are not configured.\n\n\
             File hashes are in `SHA256SUMS`. Android signing details are in \
             `android-signing.json` when included.\n\n\
             Build results: https://github.com/{repository}/actions/runs/{run_id}\n"
        ),
    )?;
    let creation = Invocation::new(GH)
        .arguments(["release", "create", &tag])
        .arguments(&files)
        .arguments(["--repo", repository.as_str(), "--target", commit.as_str()])
        .arguments(["--prerelease", "--latest=false", "--title"])
        .argument(format!("Mamark preview {run_number}.{run_attempt} ({suite})"))
        .argument("--notes-file")
        .argument(&notes)
        .inherit_streams();
    checked_output(runner, &creation, FailureOutput::Withheld)?;
    Ok(Publication { tag, files: files.len() })
}

/// Identity of an approved run, once the downloads match its artifact selection exactly.
fn approved(
    environment: &dyn Environment,
    artifacts: &Path,
    source: &SourceRun,
) -> Result<Build, PublishError> {
    if source.repository != environment.required(REPOSITORY)? {
        return Err(PublishError::OtherRepository);
    }
    // `download-artifact` can warn instead of fail when a requested artifact is absent.
    let expected: BTreeSet<&str> =
        source.artifacts.iter().map(|artifact| artifact.name.as_str()).collect();
    if expected.is_empty() {
        return Err(PublishError::EmptySelection);
    }
    if expected.len() != source.artifacts.len() {
        return Err(PublishError::DoubledSelection);
    }
    let downloads = read_directory(artifacts)?;
    let actual: BTreeSet<_> =
        downloads.iter().filter_map(|path| path.file_name()?.to_str()).collect();
    if actual != expected || actual.len() != downloads.len() {
        return Err(PublishError::SelectionMismatch);
    }
    for folder in downloads {
        if folder.is_symlink() {
            return Err(PublishError::LinkedDistribution { path: folder });
        }
        if !folder.is_dir() {
            return Err(PublishError::NotADistribution { path: folder });
        }
        if read_directory(&folder)?.is_empty() {
            return Err(PublishError::EmptyDistribution { path: folder });
        }
    }
    Ok(Build {
        repository: source.repository.clone(),
        commit: source.sha.clone(),
        run_id: source.run_id.clone(),
        run_number: source.run_number.clone(),
        run_attempt: source.run_attempt.clone(),
        suite: source.suite.clone(),
    })
}

#[cfg(test)]
mod tests {
    use std::{fs, path::PathBuf};

    use super::*;
    use crate::{
        filesystem::link_directory,
        process::{ScriptedRunner, Streams},
        release::ArtifactReference,
    };

    const OWNER: &str = "GGLinnk/mamark";

    fn downloads(folder: &str, file: &str) -> (tempfile::TempDir, PathBuf) {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input");
        fs::create_dir_all(input.join(folder)).unwrap();
        fs::write(input.join(folder).join(file), b"synthetic").unwrap();
        (directory, input)
    }

    fn source() -> SourceRun {
        SourceRun {
            repository: OWNER.to_owned(),
            sha: "a".repeat(40),
            run_id: "123".to_owned(),
            run_number: "31".to_owned(),
            run_attempt: "2".to_owned(),
            suite: "web".to_owned(),
            artifacts: vec![ArtifactReference { id: 5, name: "mamark-release-web".to_owned() }],
        }
    }

    fn gh() -> ScriptedRunner {
        ScriptedRunner::new([ScriptedRunner::succeeding("")])
    }

    fn argument_after<'call>(command: &'call [String], option: &str) -> &'call str {
        let position = command.iter().position(|part| part == option).unwrap();
        &command[position + 1]
    }

    fn publish_in(
        runner: &ScriptedRunner,
        environment: &dyn Environment,
        directory: &Path,
        output: &str,
        source: Option<&SourceRun>,
    ) -> Result<Publication, PublishError> {
        let request = PublishRequest {
            artifacts: &directory.join("input"),
            output: &directory.join(output),
            origin: match source {
                Some(source) => Origin::Approved(source),
                None => Origin::Current { suite: "web" },
            },
        };
        publish(runner, environment, &request)
    }

    #[test]
    fn publication_uses_the_exact_commit_and_no_clobber() {
        let (directory, _input) = downloads("mamark-release-web", "web.zip");
        let commit = "b".repeat(40);
        let variables = [
            (COMMIT, commit.as_str()),
            (REPOSITORY, OWNER),
            (RUN_ID, "123"),
            (RUN_NUMBER, "32"),
            (RUN_ATTEMPT, "1"),
        ];
        let runner = gh();
        publish_in(&runner, &variables, directory.path(), "output", None).unwrap();
        let calls = runner.calls();
        let command = calls[0].command_line();
        assert_eq!(command[..4], ["gh", "release", "create", "preview-32.1-bbbbbbb"]);
        assert!(command.contains(&"--prerelease".to_owned()));
        assert!(!command.contains(&"--clobber".to_owned()));
        assert_eq!(argument_after(&command, "--target"), commit);
        assert_eq!(calls[0].streams, Streams::Inherited);
    }

    #[test]
    fn promotion_does_not_rebuild_or_use_the_release_workflow_commit() {
        let (directory, _input) = downloads("mamark-release-web", "mamark-web.zip");
        let other_commit = "b".repeat(40);
        let variables = [
            (REPOSITORY, OWNER),
            (COMMIT, other_commit.as_str()),
            (RUN_ID, "999"),
            (RUN_NUMBER, "1"),
        ];
        let runner = gh();
        let source = source();
        let publication =
            publish_in(&runner, &variables, directory.path(), "output", Some(&source)).unwrap();
        assert_eq!(publication.tag, "preview-31.2-aaaaaaa");
        let calls = runner.calls();
        assert_eq!(calls.len(), 1);
        let command = calls[0].command_line();
        assert_eq!(command[..4], ["gh", "release", "create", "preview-31.2-aaaaaaa"]);
        assert_eq!(argument_after(&command, "--target"), "a".repeat(40));
        assert_eq!(argument_after(&command, "--title"), "Mamark preview 31.2 (web)");
        assert!(!command.contains(&"--clobber".to_owned()));
        let output = directory.path().join("output");
        let manifest: serde_json::Value =
            serde_json::from_slice(&fs::read(output.join("release.json")).unwrap()).unwrap();
        assert_eq!(manifest["workflow_run"], 123);
        assert_eq!(manifest["commit"], "a".repeat(40));
        assert_eq!(fs::read(output.join("mamark-web.zip")).unwrap(), b"synthetic");
        let notes = fs::read_to_string(directory.path().join(NOTES_FILE)).unwrap();
        assert!(notes.ends_with("https://github.com/GGLinnk/mamark/actions/runs/123\n"));
        assert_eq!(
            argument_after(&command, "--notes-file"),
            directory.path().join(NOTES_FILE).to_str().unwrap()
        );
    }

    #[test]
    fn a_missing_selected_distribution_prevents_a_partial_release() {
        let (directory, _input) = downloads("mamark-release-web", "mamark-web.zip");
        let mut source = source();
        let android = "mamark-release-android".to_owned();
        source.artifacts.push(ArtifactReference { id: 6, name: android });
        let runner = ScriptedRunner::new([]);
        let variables = [(REPOSITORY, OWNER)];
        let error = publish_in(&runner, &variables, directory.path(), "output", Some(&source));
        assert!(matches!(error.unwrap_err(), PublishError::SelectionMismatch));
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn another_repository_and_an_empty_selected_directory_are_rejected() {
        let (directory, input) = downloads("mamark-release-web", "mamark-web.zip");
        let runner = ScriptedRunner::new([]);
        let source = source();
        let other = [(REPOSITORY, "other/repo")];
        let error = publish_in(&runner, &other, directory.path(), "output1", Some(&source));
        assert!(matches!(error.unwrap_err(), PublishError::OtherRepository));
        fs::remove_file(input.join("mamark-release-web/mamark-web.zip")).unwrap();
        let same = [(REPOSITORY, OWNER)];
        let error = publish_in(&runner, &same, directory.path(), "output2", Some(&source));
        assert!(matches!(error.unwrap_err(), PublishError::EmptyDistribution { .. }));
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn a_run_publishes_its_own_build_without_source_metadata() {
        let (directory, _input) = downloads("mamark-release-web", "mamark-web.zip");
        let commit = "a".repeat(40);
        let variables = [
            (COMMIT, commit.as_str()),
            (REPOSITORY, OWNER),
            (RUN_ID, "123"),
            (RUN_NUMBER, "31"),
            (RUN_ATTEMPT, "2"),
        ];
        let runner = gh();
        publish_in(&runner, &variables, directory.path(), "output", None).unwrap();
        assert_eq!(runner.calls()[0].command_line()[3], "preview-31.2-aaaaaaa");
    }

    #[test]
    fn a_selection_that_is_empty_or_names_an_artifact_twice_is_rejected() {
        let (directory, _input) = downloads("mamark-release-web", "mamark-web.zip");
        let runner = ScriptedRunner::new([]);
        let variables = [(REPOSITORY, OWNER)];
        let mut twice = source();
        twice.artifacts.extend(source().artifacts);
        let mut none = source();
        none.artifacts.clear();
        let refused = |output: &str, source: &SourceRun| {
            publish_in(&runner, &variables, directory.path(), output, Some(source)).unwrap_err()
        };
        let doubled = refused("output1", &twice);
        assert!(matches!(doubled, PublishError::DoubledSelection), "{doubled}");
        let empty = refused("output2", &none);
        assert!(matches!(empty, PublishError::EmptySelection), "{empty}");
        assert_ne!(doubled.to_string(), empty.to_string());
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn a_selected_distribution_that_is_a_link_or_a_file_is_rejected() {
        let directory = tempfile::tempdir().unwrap();
        let input = directory.path().join("input");
        fs::create_dir_all(&input).unwrap();
        let elsewhere = directory.path().join("elsewhere");
        fs::create_dir_all(&elsewhere).unwrap();
        fs::write(elsewhere.join("web.zip"), b"synthetic").unwrap();
        let selected = input.join("mamark-release-web");
        let runner = ScriptedRunner::new([]);
        let variables = [(REPOSITORY, OWNER)];
        let source = source();
        let publish = |output: &str| {
            publish_in(&runner, &variables, directory.path(), output, Some(&source)).unwrap_err()
        };
        link_directory(&elsewhere, &selected);
        let error = publish("output1");
        assert!(matches!(error, PublishError::LinkedDistribution { .. }), "{error}");
        let linked = error.to_string();
        #[cfg(windows)]
        fs::remove_dir(&selected).unwrap();
        #[cfg(unix)]
        fs::remove_file(&selected).unwrap();
        fs::write(&selected, b"a file, not a folder").unwrap();
        let error = publish("output2");
        assert!(matches!(error, PublishError::NotADistribution { .. }), "{error}");
        assert_ne!(linked, error.to_string());
        assert!(runner.calls().is_empty());
    }

    #[test]
    fn an_invalid_sequence_or_a_failed_creation_is_reported() {
        let (directory, _input) = downloads("mamark-release-web", "mamark-web.zip");
        let variables = [(REPOSITORY, OWNER)];
        let mut invalid = source();
        invalid.run_number = "31.5".to_owned();
        let runner = ScriptedRunner::new([ScriptedRunner::failing(1, "")]);
        let error = publish_in(&runner, &variables, directory.path(), "output1", Some(&invalid));
        assert!(matches!(
            error.unwrap_err(),
            PublishError::Sequence { field: SequenceField::RunNumber }
        ));
        let source = source();
        let error = publish_in(&runner, &variables, directory.path(), "output2", Some(&source));
        assert_eq!(error.unwrap_err().to_string(), "gh failed with exit code 1");
    }
}
