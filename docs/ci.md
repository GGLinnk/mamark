# Workflows

Hosted jobs run only when started by hand.  
No push, tag or pull request starts one.

## Build and validate

Run **Validate and package**, choose a suite and, for Rust or desktop, its runner.  
The default is the Rust suite on Linux, and `full` asks for an explicit confirmation.

| Suite | What it does |
| --- | --- |
| `rust` | Format, tests and lints of every crate but the application, acceptance test, command line and C library |
| `web` | Lints of the WebAssembly crate, frontend checks, browser tests, web and package archives |
| `desktop` | Tests and lints of the application, installers, and on Linux a test of the running application |
| `android` | One signed debug APK, on `main` only |
| `ios` | Simulator application |
| `source` | Source archive |
| `full` | All of them, with the Android emulator test |

The Android emulator test is a separate option of the `android` suite.  
An APK built without it was not tested on a device.

The `publish_release` option calls **Release** once the selected jobs succeed.  
A failed or cancelled job blocks publication.

## Release without rebuilding

Run **Release** with `source_run_id`, the ID of a run whose build and test jobs succeeded.  
It publishes the files of that run without building or signing again.  
A first job, which can only read the repository, compiles the release tool.

The publishing job checks the commit and checksum of that tool, and compiles nothing.  
The source run must have been started by hand from `main` in this repository.  
Expired or missing files, failed jobs and mixed commits are refused.

The tag, checksums and commit of a release are those of its build.  
A published file is never replaced.

## Publish the web application

Run **Publish the web application** on `main` to put it at <https://gglinnk.github.io/mamark/>.  
A run on another branch publishes nothing.

It runs the build and tests of the `web` suite, from the same workflow file.  
It then tests the site of the web archive, licence included, served below `/mamark/`.  
The site is deployed only when all of this succeeded, by a job that builds nothing.

The repository needs one setting: under **Settings**, **Pages**, set the source to **GitHub Actions**.

For a returning visitor, the first visit after a publication still shows the former version.  
The new one is fetched during that visit, and shown once every tab of the site was closed and it is opened again.

## Dependency lockfiles

**Refresh dependency lockfiles** resolves both lockfiles from `main` and uploads them as an artifact.  
It commits nothing: review them, validate a build with them, then commit them.

## Shared frontend

**Native frontend** builds the interface and icons of the native applications once for every platform.  
Its cache is reused only when every input is identical: sources, assets, patches, scripts, lockfile and configuration.

Each native job verifies the commit and file hashes of what it downloads.  
A local Tauri build compiles the frontend itself.

## Caches

| Cache | Scope |
| --- | --- |
| Bun downloads | Operating system, processor, Bun version and lockfile |
| Rust build outputs | Build family, host, compiler, environment and lockfile |
| Native interface and icons | Exact inputs of the interface |
| Gradle | Managed by `gradle/actions/setup-gradle` |

A cache never replaces a test, a signature check or a version check.  
Signing keys are in no cache and are removed from the runner after use.  
Intermediate artifacts expire, and published files do not.

## Local checks

```sh
cargo test --locked -p xtask
bun install --frozen-lockfile
bun test ./typescript/apps/mamark/scripts/native_frontend.test.ts
```

They start no workflow and publish nothing.
