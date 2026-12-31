# Build

These commands build Mamark from source.  
The released applications need no development tool.

## Setup

Install Rust and the Bun version that `package.json` names.  
Native applications also need the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/).

```sh
git clone https://github.com/GGLinnk/mamark.git
cd mamark
```

The Cargo and Bun workspaces are at the root of the repository, and their members in `rust/` and `typescript/`.  
Every command of this guide runs from that root.  
The Cargo and Bun lockfiles are committed, and every build uses them as they are.

## Command line and C library

```sh
cargo build --locked --release -p mamark -p mamark-ffi
```

Both are written to the release folder of the Cargo build directory, `target/release` by default.  
The C header is [`mamark.h`](../rust/crates/mamark-ffi/include/mamark.h).  
After a failed call, `mamark_last_error_code` gives its cause as one of the codes of that header.

To install the command line for the current user:

```sh
cargo install --locked --path rust/apps/mamark-cli
```

## Desktop

To start the application:

```sh
bun install --frozen-lockfile
bun run tauri dev
```

To package the application:

```sh
bun run tauri build
```

Installers are written to `release/bundle` in the Cargo build directory, `target` by default.  
The tracked icons are enough to start the application, and to package it on Windows.  
Run `bun run icons` before packaging on Linux or macOS: it draws the other icons from `typescript/apps/mamark/public/icon.svg`.

Before assembling them, Tauri runs `cargo xtask release prepare-bundle`.  
On Windows, it removes the DLL of the C library from the `release` and `debug` folders of that directory.  
An installer then carries the application only, and the next build of the library puts the DLL back.

## Android

Install the SDK and NDK of the [Tauri Android setup](https://v2.tauri.app/start/prerequisites/#android).

Then, after installing the dependencies:

```sh
bun run icons
bun run android:init
bun run android:dev
```

One debug APK for both ARM64 and x86_64 is built with:

```sh
bun run android:build --debug --apk --target aarch64 x86_64
```

It is written under `rust/apps/mamark-app/gen/android/app/build/outputs/apk`.

## iOS

Building for iOS needs macOS and the [Tauri iOS prerequisites](https://v2.tauri.app/start/prerequisites/#ios).  
The iOS build has not been run: it is not proven.

```sh
bun run icons
bun run ios:init
bun run ios:dev
```

A build for the ARM64 simulator is made with:

```sh
bun run ios:build --debug --target aarch64-sim
```

It is written under `rust/apps/mamark-app/gen/apple/build` and cannot be installed on a device.

## Web

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-pack --locked
bun install --frozen-lockfile
bun run build
```

The application is written to `typescript/apps/mamark/dist`.  
The WebAssembly package is written to `typescript/apps/mamark/src/lib/wasm/pkg`.  
`bun run dev` serves it for development, and `bun run preview` serves the production build.

The web application is static files to host.  
It has no single-file build.

Its addresses are relative, so it can be hosted below any path.  
To try the production build below the path of the [published site](ci.md#publish-the-web-application):

```sh
bun run preview --base /mamark/
```

Unlike GitHub Pages, this server answers an unknown address with the application.  
`bun run test:e2e tests/pages` checks the build as GitHub Pages serves it, in each browser of the tests.  
`MAMARK_SITE` names another folder to check, by its absolute path.

## Tests

```sh
cargo fmt --all --check
cargo test --locked --workspace --all-features
cargo clippy --locked --workspace --all-targets --all-features -- -D warnings
cargo xtask bindings --root . --check
```

The application crate builds only after the frontend and on a system with its native libraries.  
Add `--exclude mamark-app` to run the rest without them.

The acceptance test runs the built command line and C library on a synthetic image:

```sh
cargo build --locked --release -p mamark -p mamark-ffi
cargo xtask smoke target/release/mamark
```

On Windows, the binary is `target/release/mamark.exe`.

The frontend checks:

```sh
bun install --frozen-lockfile
bun run build:wasm
bun run check
bun run test
bun run test:wasm
bun run build
bun run browsers:install
bun run test:e2e
```

Tests use synthetic images, never identity documents.

The [platform guide](platforms.md) lists the tests provided for each target.
