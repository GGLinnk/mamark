# Platforms

The workflows have a job for each target in this table.  
A job is not evidence that the target works: each commit has the evidence of its own runs.

| Deliverable | Targets of the workflows | Acceptance provided |
| --- | --- | --- |
| Rust crate | Windows x64, Linux x64, macOS ARM64, WebAssembly | Unit and integration tests, on WebAssembly lints only |
| Command line | Windows x64, Linux x64, macOS ARM64 | Mark, preview, verify and pipes |
| C library | Windows, Linux and macOS libraries | Foreign calls, memory ownership, preview |
| JavaScript package | WebAssembly with TypeScript types | Engine and browser tests |
| Web application | Chromium, Firefox, WebKit, mobile viewport | Import, preview, export, verify; offline processing and updates below a sub-path |
| Desktop | NSIS, MSI, DEB, RPM, AppImage, app, DMG | Packaging, and a test of the running application on Linux |
| Android | ARM64 and x86_64 debug APK | Emulator test of the installed APK |
| iOS | ARM64 simulator | Build only |

Browser tests do not stand for native WebView, Android or iOS tests.  
The Android emulator test injects a synthetic file, so it says nothing about pickers or providers.

The iOS build has not been run with the present tooling, and is not proven.

Debug APKs and simulator builds are not store releases.  
Desktop signing, notarisation and store submission are not set up.

## Not built

- Android: native pickers, content providers, incoming and outgoing shares.
- Android: handling of insets, cutouts, back and process recreation beyond the web page.
- iOS: document pickers, share extensions and tests on a device.
- HEIC, PDF, animated and multipage input.
- Shaping of complex scripts.

Windows and Linux ARM64 and Intel macOS have no build job.
