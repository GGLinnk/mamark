# Architecture

One engine processes images, and every program that uses it is an adapter.

| Component | Role |
| --- | --- |
| `rust/crates/mamark-core` | Validation, decoding, visible rendering, invisible mark, verification and preview |
| `rust/crates/mamark-request` | Requests of the adapters: bounded options, error codes and the request protocol |
| `rust/apps/mamark-cli` | The `mamark` command line: arguments, variables and bounded files |
| `rust/crates/mamark-ffi` | The C library and its memory contract |
| `rust/crates/mamark-wasm` | The WebAssembly package |
| `rust/apps/mamark-app` | The native application: binary IPC and platform dialogs |
| `typescript/apps/mamark/src` | The interface, shared by the native and web applications |
| `rust/xtask` | Signing, packaging, publication, acceptance checks and generated constants |

The engine has no network, file dialog or application state.  
It reads PNG, JPEG and WebP and writes PNG.

## Interface

The build selects the native or the browser engine.  
Native applications carry no WebAssembly package.  
The browser renders in a worker, off the interface thread.

The limits, option ranges, error codes and request protocol of the interface are generated from the Rust constants.  
`cargo xtask bindings --root .`, run from the root of the repository, writes them, and `--check` refuses a difference.

The WebAssembly package reports a failed call by throwing an object with `code`, `name` and `message`.  
`code` is the number of the cause, as `mamark.h` of the C library lists it.

## Native requests

The application states its request encoding once per session.  
Desktop and iOS send raw bytes.  
Android sends a versioned, bounded Base64 envelope, because Tauri takes no raw body there.

Preparing a preview, marking and verification send one frame: magic, lengths, options, font and image.  
Saving sends the PNG alone, with the proposed file name in a header.  
A preview render sends the session identifier and the visible settings as JSON.

No operation is retried, and the encoding is never guessed from the user agent.  
The save dialog returns a location of the platform, which the application uses as it is.

## Privacy

No document is uploaded, and no usage data is collected.  
The web application caches its own files only.  
Images, keys and previews stay in memory until you save an export.

The operating system can still swap or dump that memory, and a compromised device exposes it.
