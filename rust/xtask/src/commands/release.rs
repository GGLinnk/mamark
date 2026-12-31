use anyhow::Context;

use crate::{
    cli::ReleaseCommand,
    environment::{Environment, ProcessEnvironment, REPOSITORY, RUN_ID},
    process::SystemRunner,
    release::{
        Origin, PackageRequest, PublishRequest, ResolveRequest, SourceRun, package, prepare_bundle,
        publish, record, resolve,
    },
};

/// Run a `release` command, reporting what it created.
///
/// # Errors
///
/// Staging, publication or resolution fails.
pub fn release(command: ReleaseCommand) -> anyhow::Result<()> {
    let (runner, environment) = (SystemRunner::default(), ProcessEnvironment);
    match command {
        ReleaseCommand::Package { kind, root, output, platform, arch } => {
            let request = PackageRequest { kind, root: &root, output: &output, platform, arch };
            for asset in package(&runner, &environment, &request)? {
                eprintln!("release-assets: staged {}", asset.display());
            }
        }
        ReleaseCommand::PrepareBundle { root } => {
            for library in prepare_bundle(&runner, &environment, &root)? {
                eprintln!(
                    "release-assets: removed {}, which no installer carries",
                    library.display()
                );
            }
        }
        ReleaseCommand::Publish { artifacts, output, source_run, suite } => {
            let source = source_run.as_deref().map(SourceRun::read).transpose()?;
            let origin = match &source {
                Some(source) => {
                    if suite.is_some() {
                        eprintln!("release-assets: --suite is ignored, the source run states it");
                    }
                    Origin::Approved(source)
                }
                None => Origin::Current {
                    suite: suite.as_deref().context("a direct publication needs --suite")?,
                },
            };
            let request = PublishRequest { artifacts: &artifacts, output: &output, origin };
            let publication = publish(&runner, &environment, &request)?;
            eprintln!(
                "release-assets: created {} with {} files",
                publication.tag, publication.files
            );
        }
        ReleaseCommand::Source { run_id, results, output } => {
            let repository = environment.required(REPOSITORY)?;
            let current_run = environment.required(RUN_ID)?;
            let request = ResolveRequest {
                repository: &repository,
                run_id: &run_id,
                current_run: &current_run,
                results: &results,
            };
            let source = resolve(&runner, &environment, &request)?;
            record(&environment, &source, &output)?;
            eprintln!(
                "release-source: reusing run {} with {} distribution(s)",
                source.run_id,
                source.artifacts.len()
            );
        }
    }
    Ok(())
}
