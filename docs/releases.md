# Releases

Mamark is downloaded from [GitHub Releases](https://github.com/GGLinnk/mamark/releases).  
Actions artifacts only carry files between jobs.

## Publish

Run **Validate and package** by hand, after accepting the cost of the runners.  
Leave `publish_release` on to publish the files of the successful jobs.

Publication waits for every selected job, the Android emulator test included.  
It creates a prerelease named `preview-<run>.<attempt>-<commit>` on the commit that was built.

APKs and installers are downloaded as they are.  
Every application bundle is given the licence: the Windows installers and the APK were checked to hold it.  
The command line, the C library, the web application and the JavaScript package are archives, each with the licence.  
The web application and the native one are built into the same folder.  
Packaging refuses a frontend built for the native one: build the web application first.

Archives for Linux and macOS keep executable permissions.  
A simulator build cannot be installed on an iPhone or iPad.

Each release has `SHA256SUMS` and `release.json`.  
A release with APKs also has the public certificate and `android-signing.json`: fingerprint, application ID, version code, architectures and hashes.

A checksum detects a changed download, and does not prove where the file comes from.

## Android identity

Every published APK is signed with the same private key.  
A runner restores that key and never generates another.

The key is the repository secret `ANDROID_DEBUG_KEYSTORE_B64`.  
The SHA-256 fingerprint of its certificate is pinned in the repository variable `ANDROID_DEBUG_CERT_SHA256`.

A missing secret, another certificate, another application ID or an invalid signature stops the build.  
`apksigner` and `aapt` of the Android SDK check each APK before it is staged.  
Changing the signing identity needs a planned migration.

## One-time setup

Install [Rust](https://rustup.rs/), a JDK for `keytool` and the [GitHub CLI](https://cli.github.com/).  
Sign in with an account that manages the Actions secrets and variables of the repository.

```sh
gh auth login
cargo xtask signing init --repository GGLinnk/mamark
```

The command creates `~/.mamark/signing/debug.keystore`, uploads it as the secret and records the fingerprint.  
It prints neither the key nor its encoding, and starts no job.  
Running it again reuses the key, and it refuses to replace another identity in the repository.

A keystore path inside a mamark checkout is refused.  
Interrupting the command removes the key it staged.  
A forced kill, the quit signal (`Ctrl-\`) or closing the console on Windows can leave that key in the temporary folder.

On Windows, so can a launcher in front of `keytool` that keeps the file open for more than a few seconds.

To use a keystore you already have:

```sh
cargo xtask signing init --keystore /secure/backup/debug.keystore --repository GGLinnk/mamark
```

It must use the standard Android debug alias and passwords, which are public conventions and protect nothing.  
Keep the private file in an encrypted backup, and never add it to Git or to a release.  
A certificate or an APK cannot rebuild a lost private key.

## Updating installed previews

An installed application updates only from an APK with the same application ID and certificate.  
An installation signed with another key has to be uninstalled first, which deletes its data: export what you need before.  
A certificate mismatch is otherwise a fault to investigate, not a reason to uninstall.

The version code of an APK grows with the number of the workflow run, then with the attempt.  
`cargo xtask signing config` computes it, and refuses a run that has none.  
Start a new run for a new update: an older run that is run again keeps a lower code.

## Local checks

```sh
cargo test --locked -p xtask
```

The signing test creates temporary keys with the JDK and fails without `keytool`.  
It checks that setup never regenerates a key, and that two restores give the same certificate.

Some tests create symbolic links, which Windows allows in developer mode or in an elevated console.  
On Windows, some also substitute a free drive letter and use the administrative share of the local drive.  
On Unix, run them as an ordinary user, since permissions do not stop root.

GitHub and the Android SDK are simulated: these tests do not show that a release or an update happened.

## References

[Android signing](https://developer.android.com/studio/publish/app-signing), [apksigner](https://developer.android.com/tools/apksigner), [Tauri Android version codes](https://v2.tauri.app/distribute/google-play/) and [GitHub release creation](https://cli.github.com/manual/gh_release_create).
