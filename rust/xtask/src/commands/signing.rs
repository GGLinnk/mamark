use std::path::{self, PathBuf};

use anyhow::Context;

use crate::{
    cli::SigningCommand,
    environment::ProcessEnvironment,
    filesystem::{FilesystemError, expand_home},
    process::{Interruption, SystemRunner},
    signing::{
        DEFAULT_KEYSTORE, StageRequest, initialize, restore, upload, verify_and_stage,
        write_android_config,
    },
};

/// Run a `signing` command against the real tools and environment.
///
/// # Errors
///
/// The command fails.
pub fn signing(command: SigningCommand) -> anyhow::Result<()> {
    let environment = ProcessEnvironment;
    // The two commands that stage a private key catch interruptions, to remove it first.
    let runner = match command {
        SigningCommand::Init { .. } | SigningCommand::Restore { .. } => {
            SystemRunner::stoppable(Interruption::watch()?)
        }
        SigningCommand::Config { .. } | SigningCommand::Verify { .. } => SystemRunner::default(),
    };
    match command {
        SigningCommand::Init { keystore, repository } => {
            let home = std::env::home_dir();
            let keystore = match keystore {
                Some(keystore) => keystore,
                None => {
                    let home = home.clone().ok_or(FilesystemError::UnknownHome)?;
                    DEFAULT_KEYSTORE.iter().fold(home, |path: PathBuf, part| path.join(part))
                }
            };
            let expanded = expand_home(&keystore, home.as_deref())?;
            let destination = path::absolute(&expanded)
                .with_context(|| format!("cannot make {} absolute", expanded.display()))?;
            let digest = initialize(&runner, &destination)?;
            if let Some(repository) = repository.filter(|name| !name.is_empty()) {
                upload(&runner, &destination, &repository)?;
            }
            println!(
                "Certificate SHA-256: {digest}\nKeep an offline backup of {}",
                keystore.display()
            );
        }
        SigningCommand::Restore { keystore } => {
            let digest = restore(&runner, &environment, &keystore)?;
            println!("Restored certificate SHA-256: {digest}");
        }
        SigningCommand::Config { output } => {
            let code = write_android_config(&environment, &output)?;
            println!("Android versionCode: {code}");
        }
        SigningCommand::Verify { apks, build_tools, config, keystore, output } => {
            let request = StageRequest {
                apks: &apks,
                build_tools: &build_tools,
                config: &config,
                keystore: &keystore,
                output: &output,
            };
            let staged = verify_and_stage(&runner, &environment, &request)?;
            eprintln!("android-signing: verified and staged {} APK(s)", staged.len());
        }
    }
    Ok(())
}
