use crate::{environment::EnvironmentError, github::IdentifierError, release::SequenceField};

/// A workflow run whose files must not be published.
#[derive(Debug, thiserror::Error)]
pub enum ValidationError {
    #[error("The build is not the requested run")]
    OtherRun,
    #[error("The build does not belong to this repository")]
    OtherRepository,
    #[error("Only the validation workflow can provide release files")]
    OtherWorkflow,
    #[error("Only a build of main can provide release files")]
    OtherBranch,
    #[error("Release input must come from an explicitly dispatched build")]
    NotDispatched,
    #[error("The run names no source commit")]
    MissingCommit,
    #[error("The source commit is invalid")]
    Commit(#[from] IdentifierError),
    #[error("Invalid {}", field.api_name())]
    Sequence { field: SequenceField },
    #[error("No successful build jobs")]
    NoSuccessfulBuildJob,
    #[error("A build or validation job did not succeed")]
    BuildJobFailed,
    #[error("The selected build has not completed successfully")]
    NotSuccessful,
    #[error("Only validation can publish its still-running workflow")]
    NotValidationWorkflow,
    #[error("The validation job results are not JSON")]
    Results(#[source] serde_json::Error),
    #[error("The complete validation job results are required")]
    IncompleteResults,
    #[error("A selected validation job did not succeed")]
    ValidationJobFailed,
    #[error("No distribution job succeeded")]
    NoDistributionJob,
    #[error(transparent)]
    Environment(#[from] EnvironmentError),
}
