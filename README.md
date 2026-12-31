# Mamark

Mamark marks copies of sensitive images, such as an identity document, with the name of whoever receives them.  
Your images stay on your device.

You can use it in your browser at [gglinnk.github.io/mamark](https://gglinnk.github.io/mamark/).

## What it does

- Prints crossed, multicoloured text across a copy of an image.
- Composes that text from a recipient, a purpose and optional validity dates, or takes your own.
- Adds an invisible mark that is checked with the message and your secret key.
- Shows the visible mark before you export.
- Reads PNG, JPEG and WebP, and writes an opaque PNG without the metadata of the original.
- Runs as an application, a web page, a command line tool or a library.

## Downloads

You can download Mamark from the [releases page](https://github.com/GGLinnk/mamark/releases).  
A release holds what its build produced.

| Variant | Distribution |
| --- | --- |
| Desktop | Windows, Linux and macOS installers |
| Android | Debug APK |
| iOS | Simulator build, which cannot be installed on a device |
| Web | Browser application to host, installable as an app |
| Command line | Native executable |
| Libraries | C library and JavaScript package |

The Rust crate, `rust/crates/mamark-core`, is not attached to releases: it is used from this repository.  
The [platform guide](docs/platforms.md) lists the targets of each variant and the tests provided for them.

## Usage

Choose an image, write a message or name a recipient, then adjust the mark and compare the preview with the original.  
The preview shows the visible mark, and the invisible one is added when you export.  
To check a copy later you need the exact message and the secret key, so keep the key apart from the image.

### Keyboard shortcuts

On macOS, Command takes the place of Ctrl.

| Shortcut | Action |
| --- | --- |
| Alt+Shift+O | Choose the image |
| Ctrl+Enter | Protect the image, or check it |
| Ctrl+Shift+Enter | Save the result |

### Command line

```sh
mamark preview -i copy.jpg -o preview.png --label "COPY FOR RECIPIENT / PURPOSE"

# MAMARK_KEY holds the secret used to mark and to verify.
mamark mark -i copy.jpg -o protected.png --label "COPY FOR RECIPIENT / PURPOSE"
mamark verify -i protected.png --label "COPY FOR RECIPIENT / PURPOSE" --json
```

A file name of `-` stands for standard input or output, and an existing file is never overwritten.  
`mamark <command> --help` shows the default of each option that has one.

| Option | Variable | Commands | Meaning |
| --- | --- | --- | --- |
| `-i`, `--input` | `MAMARK_INPUT` | all | Image to read |
| `-o`, `--output` | `MAMARK_OUTPUT` | mark, preview | PNG to create |
| `--label` | `MAMARK_LABEL` | all | Text of the mark |
| `--key` | `MAMARK_KEY` | mark, verify | Secret of the invisible mark |
| `--no-invisible` | `MAMARK_NO_INVISIBLE` | mark | Visible mark only, without a key |
| `--opacity` | `MAMARK_OPACITY` | mark, preview | Opacity of the text |
| `--density` | `MAMARK_DENSITY` | mark, preview | Density of the grid |
| `--font-size` | `MAMARK_FONT_SIZE` | mark, preview | Size of the text |
| `--no-cross` | `MAMARK_NO_CROSS` | mark, preview | No crossing text nor diagonals |
| `--font` | `MAMARK_FONT` | mark, preview | TrueType or OpenType font |
| `--max-edge` | `MAMARK_MAX_EDGE` | preview | Longest edge of the preview |
| `--json` | `MAMARK_JSON` | verify | Report as JSON |
| `--max-input-bytes` | `MAMARK_MAX_INPUT_BYTES` | all | Largest image file |
| `--max-pixels` | `MAMARK_MAX_PIXELS` | all | Most pixels of an image |
| `--max-image-side` | `MAMARK_MAX_IMAGE_SIDE` | all | Largest width or height |
| `--max-decode-allocation-bytes` | `MAMARK_MAX_DECODE_ALLOCATION_BYTES` | all | Memory bound of the decoder |
| `--max-font-bytes` | `MAMARK_MAX_FONT_BYTES` | mark, preview | Largest font file |
| `--max-preview-edge` | `MAMARK_MAX_PREVIEW_EDGE` | preview | Largest preview edge accepted |

A value taken from a variable is announced on the error output, without the value itself.  
The variable of a yes or no option is refused when it is empty or is neither yes nor no.

No mark is drawn on an image with a side past the length `mamark mark --help` states for `--max-image-side`.  
Raising that option does not move this limit.

| Exit code | Meaning |
| --- | --- |
| `0` | Done, and for `verify` the mark matches |
| `1` | The command failed, or the command line was refused |
| `2` | `verify` found no matching mark |

## Development

From the root of a clone, with Rust, Bun and the [Tauri prerequisites](https://v2.tauri.app/start/prerequisites/) installed:

```sh
bun install --frozen-lockfile
bun run tauri dev
```

The [build guide](docs/build.md) covers setup, packaging and tests, and the [architecture guide](docs/architecture.md) the components.  
The [workflow guide](docs/ci.md) and the [release guide](docs/releases.md) cover publication and Android signing.  
The [preview guide](docs/preview.md) and the [watermark guide](docs/watermark-roadmap.md) describe the mark itself.

## Limits

No watermark is impossible to remove.  
A detected mark does not prove who holds a document, nor that it is authentic or unchanged.  
Mamark has had no independent security audit, and the [security guide](SECURITY.md) says how to handle sensitive documents.

## License

Mamark is released under the [MIT license](LICENSE).
