use std::{fs::OpenOptions, io::Write, path::Path};

use crate::{
    environment::{Environment, STEP_OUTPUT, STEP_SUMMARY},
    filesystem::{FilesystemError, write},
    json::{Layout, document},
    release::{RecordError, SourceRun},
};

/// Hand an approved build to the following steps of the release job.
///
/// Writes the description read by `release publish`, the step outputs and the job summary.
///
/// # Errors
///
/// A step variable is missing or a file cannot be written.
pub fn record(
    environment: &dyn Environment,
    source: &SourceRun,
    output: &Path,
) -> Result<(), RecordError> {
    let description = document(source, Layout::Indented).map_err(RecordError::Encode)?;
    write(output, description)?;
    let ids: Vec<String> =
        source.artifacts.iter().map(|artifact| artifact.id.to_string()).collect();
    let outputs = format!("run_id={}\nartifact_ids={}\n", source.run_id, ids.join(","));
    append(environment.required(STEP_OUTPUT)?.as_ref(), &outputs)?;
    let summary = format!(
        "Reusing build **{}**, commit `{}`.\n\nNo distribution is rebuilt by Release.\n",
        source.run_id, source.sha
    );
    append(environment.required(STEP_SUMMARY)?.as_ref(), &summary)?;
    Ok(())
}

fn append(path: &Path, text: &str) -> Result<(), FilesystemError> {
    OpenOptions::new()
        .append(true)
        .create(true)
        .open(path)
        .and_then(|mut file| file.write_all(text.as_bytes()))
        .map_err(|source| FilesystemError::Write { path: path.to_path_buf(), source })
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;
    use crate::release::ArtifactReference;

    #[test]
    fn the_outputs_are_appended_to_what_earlier_steps_wrote() {
        let directory = tempfile::tempdir().unwrap();
        let path = |name: &str| directory.path().join(name);
        fs::write(path("outputs"), "earlier=1\n").unwrap();
        let artifact = |id| ArtifactReference { id, name: format!("mamark-release-{id}") };
        let source = SourceRun {
            repository: "GGLinnk/mamark".to_owned(),
            sha: "a".repeat(40),
            run_id: "123".to_owned(),
            run_number: "31".to_owned(),
            run_attempt: "2".to_owned(),
            suite: "web".to_owned(),
            artifacts: vec![artifact(7), artifact(5)],
        };
        let outputs = path("outputs").to_string_lossy().into_owned();
        let summary = path("summary").to_string_lossy().into_owned();
        let variables = [(STEP_OUTPUT, outputs.as_str()), (STEP_SUMMARY, summary.as_str())];
        record(&variables, &source, &path("release-source.json")).unwrap();
        let written = fs::read_to_string(path("outputs")).unwrap();
        assert_eq!(written, "earlier=1\nrun_id=123\nartifact_ids=7,5\n");
        assert!(fs::read_to_string(path("summary")).unwrap().contains("commit `aaaa"));
        let reread = SourceRun::read(&path("release-source.json")).unwrap();
        assert_eq!(reread.artifacts, source.artifacts);
    }
}
