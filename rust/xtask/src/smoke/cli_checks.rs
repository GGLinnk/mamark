use std::{ffi::OsStr, io::Cursor, path::Path};

use super::{
    SmokeError,
    constants::{
        DETECTED, FAILURE, KEY, KEY_VARIABLE, LABEL, NOT_DETECTED, OTHER_KEY, PNG_SIGNATURE,
        PREVIEW_EDGE, PREVIEW_SIZE, SUCCESS, WRONG_LABEL,
    },
};
use crate::{
    filesystem::{read, write},
    fixture::COMMENT,
    process::{CommandRunner, Completed, Invocation, Termination},
};

/// One binary under test.
struct Cli<'run> {
    runner: &'run dyn CommandRunner,
    binary: &'run Path,
}

impl Cli<'_> {
    /// Run the binary with or without a secret key and require an exit code.
    fn run<A: AsRef<OsStr>>(
        &self,
        key: Option<&str>,
        arguments: &[A],
        input: Option<&[u8]>,
        expected: i32,
    ) -> Result<Completed, SmokeError> {
        let mut invocation = Invocation::new(self.binary)
            .arguments(arguments.iter().map(|argument| argument.as_ref().to_owned()))
            .variable(KEY_VARIABLE, key);
        if let Some(input) = input {
            invocation = invocation.input(input);
        }
        let completed = self.runner.run(&invocation)?;
        if completed.termination == Termination::Exit(expected) {
            return Ok(completed);
        }
        Err(SmokeError::ExitCode {
            arguments: invocation.arguments,
            expected,
            termination: completed.termination,
            stdout: completed.stdout,
            stderr: completed.stderr,
        })
    }
}

/// Exercise marking, verification, preview and binary pipes of the CLI.
///
/// # Errors
///
/// The binary behaves otherwise than specified, or cannot be run.
pub fn cli_checks(
    runner: &dyn CommandRunner,
    binary: &Path,
    source: &[u8],
) -> Result<(), SmokeError> {
    let directory = tempfile::tempdir().map_err(SmokeError::Workspace)?;
    let path = |name: &str| directory.path().join(name).into_os_string();
    let original = path("original.png");
    let marked = path("marked.png");
    let plain = path("visible-only.png");
    let preview = path("preview.png");
    let unchanged = || -> Result<(), SmokeError> {
        if read(original.as_ref())? == source { Ok(()) } else { Err(SmokeError::OriginalModified) }
    };
    write(original.as_ref(), source)?;
    let cli = Cli { runner, binary };
    let text = OsStr::new;
    let mark = |output: &OsStr| {
        [text("mark"), text("-i"), &original, text("-o"), output, text("--label"), text(LABEL)]
            .map(OsStr::to_owned)
    };
    let verify = |input: &OsStr, label: &str| {
        [text("verify"), text("-i"), input, text("--label"), text(label)].map(OsStr::to_owned)
    };

    cli.run(Some(KEY), &mark(&marked), None, SUCCESS)?;
    let marked_bytes = read(marked.as_ref())?;
    if !marked_bytes.starts_with(PNG_SIGNATURE) {
        return Err(SmokeError::NotPng);
    }
    if marked_bytes.windows(COMMENT.len()).any(|window| window == COMMENT.as_bytes()) {
        return Err(SmokeError::MetadataRetained);
    }
    unchanged()?;
    cli.run(Some(KEY), &verify(&marked, LABEL), None, SUCCESS)?;
    cli.run(Some(KEY), &verify(&marked, WRONG_LABEL), None, NOT_DETECTED)?;
    cli.run(Some(OTHER_KEY), &verify(&marked, LABEL), None, NOT_DETECTED)?;
    cli.run(Some(KEY), &mark(&marked), None, FAILURE)?;
    let mut visible_only = mark(&plain).to_vec();
    visible_only.push("--no-invisible".into());
    cli.run(Some(KEY), &visible_only, None, SUCCESS)?;
    cli.run(Some(KEY), &verify(&plain, LABEL), None, NOT_DETECTED)?;

    // Preview needs no secret key.
    let mut export = mark(&preview);
    export[0] = "preview".into();
    cli.run(None, &export, None, SUCCESS)?;
    let preview_bytes = read(preview.as_ref())?;
    if preview_bytes != read(plain.as_ref())? {
        return Err(SmokeError::PreviewExportMismatch);
    }
    let pipe = ["preview", "-i", "-", "-o", "-", "--label", LABEL];
    let piped = cli.run(None, &pipe, Some(source), SUCCESS)?;
    if piped.stdout != preview_bytes {
        return Err(SmokeError::BinaryOutput);
    }
    let mut reduced = pipe.to_vec();
    reduced.extend(["--max-edge", PREVIEW_EDGE]);
    let smaller = cli.run(None, &reduced, Some(source), SUCCESS)?;
    let reader = png::Decoder::new(Cursor::new(smaller.stdout)).read_info()?;
    let size = (reader.info().width, reader.info().height);
    if size != PREVIEW_SIZE {
        return Err(SmokeError::PreviewSize { found: size, expected: PREVIEW_SIZE });
    }

    let from_pipe = ["verify", "-i", "-", "--label", LABEL, "--json"];
    let verified = cli.run(Some(KEY), &from_pipe, Some(&marked_bytes), SUCCESS)?;
    let report: serde_json::Value =
        serde_json::from_slice(&verified.stdout).map_err(SmokeError::Report)?;
    if !report[DETECTED].as_bool().ok_or(SmokeError::NoDetectionResult)? {
        return Err(SmokeError::NotDetected);
    }
    unchanged()
}

#[cfg(test)]
mod tests {
    use std::{cell::Cell, fs};

    use super::*;
    use crate::process::ProcessError;

    /// The one way a stand-in `mamark` strays from the specification.
    #[derive(Clone, Copy, Debug, PartialEq, Eq)]
    enum Fault {
        None,
        Crashes,
        WritesNoPng,
        KeepsMetadata,
        ModifiesTheSource,
        DetectsAnyLabel,
        DetectsWithAnyKey,
        Overwrites,
        PreviewDiffers,
        TalksOnBinaryOutput,
        IgnoresTheEdge,
        ReportsNothingFound,
        ReportsNoResult,
    }

    /// A stand-in binary: an image is the signature followed by what was embedded in it.
    struct FakeMamark {
        fault: Fault,
        calls: Cell<usize>,
    }

    /// Value following an option.
    fn value<'call>(words: &'call [String], option: &str) -> &'call str {
        let position = words.iter().position(|word| word == option).unwrap();
        &words[position + 1]
    }

    /// A grey PNG of the given size.
    fn png_of(width: u32, height: u32) -> Vec<u8> {
        let mut content = Vec::new();
        let mut encoder = png::Encoder::new(&mut content, width, height);
        encoder.set_color(png::ColorType::Grayscale);
        let mut writer = encoder.write_header().unwrap();
        writer.write_image_data(&vec![0; (width * height) as usize]).unwrap();
        writer.finish().unwrap();
        content
    }

    impl FakeMamark {
        fn image(&self, hidden: &str) -> Vec<u8> {
            let mut image = PNG_SIGNATURE.to_vec();
            if self.fault == Fault::WritesNoPng {
                image = b"not an image".to_vec();
            }
            if self.fault == Fault::KeepsMetadata {
                image.extend_from_slice(COMMENT.as_bytes());
            }
            image.extend_from_slice(hidden.as_bytes());
            image
        }

        fn answer(&self, words: &[String], key: &str, input: Option<&[u8]>) -> (i32, Vec<u8>) {
            let source = |name: &str| match name {
                "-" => input.unwrap().to_vec(),
                name => fs::read(name).unwrap(),
            };
            match words[0].as_str() {
                "mark" => {
                    let output = value(words, "-o");
                    if fs::exists(output).unwrap() && self.fault != Fault::Overwrites {
                        return (FAILURE, Vec::new());
                    }
                    let hidden = if words.iter().any(|word| word == "--no-invisible") {
                        "visible".to_owned()
                    } else {
                        format!("mark:{key}:{}", value(words, "--label"))
                    };
                    fs::write(output, self.image(&hidden)).unwrap();
                    if self.fault == Fault::ModifiesTheSource {
                        fs::write(value(words, "-i"), b"changed").unwrap();
                    }
                    (SUCCESS, Vec::new())
                }
                "verify" => {
                    let image = String::from_utf8_lossy(&source(value(words, "-i"))).into_owned();
                    let label = value(words, "--label");
                    let detected = match self.fault {
                        Fault::DetectsAnyLabel => image.contains(&format!("mark:{key}:")),
                        Fault::DetectsWithAnyKey => image.ends_with(&format!(":{label}")),
                        _ => image.ends_with(&format!("mark:{key}:{label}")),
                    };
                    let json = words.iter().any(|word| word == "--json");
                    let found = detected && !(json && self.fault == Fault::ReportsNothingFound);
                    let report = if json && self.fault == Fault::ReportsNoResult {
                        b"{}".to_vec()
                    } else {
                        format!("{{\"{DETECTED}\":{found}}}").into_bytes()
                    };
                    (if detected { SUCCESS } else { NOT_DETECTED }, report)
                }
                _ => {
                    let reduced = words.iter().any(|word| word == "--max-edge");
                    let mut rendered = match (reduced, self.fault) {
                        (false, _) => self.image("visible"),
                        (true, Fault::IgnoresTheEdge) => png_of(512, 384),
                        (true, _) => png_of(PREVIEW_SIZE.0, PREVIEW_SIZE.1),
                    };
                    let output = value(words, "-o");
                    if output == "-" {
                        if self.fault == Fault::TalksOnBinaryOutput {
                            rendered.extend_from_slice(b"done");
                        }
                        return (SUCCESS, rendered);
                    }
                    if self.fault == Fault::PreviewDiffers {
                        rendered.push(0);
                    }
                    fs::write(output, rendered).unwrap();
                    (SUCCESS, Vec::new())
                }
            }
        }
    }

    impl CommandRunner for FakeMamark {
        fn run(&self, invocation: &Invocation<'_>) -> Result<Completed, ProcessError> {
            self.calls.set(self.calls.get() + 1);
            let words: Vec<String> = invocation
                .arguments
                .iter()
                .map(|argument| argument.to_string_lossy().into_owned())
                .collect();
            let key = invocation
                .environment
                .iter()
                .find(|(name, _)| *name == KEY_VARIABLE)
                .and_then(|(_, key)| key.as_deref()?.to_str())
                .unwrap_or_default();
            let (code, stdout) = if self.fault == Fault::Crashes {
                (FAILURE, Vec::new())
            } else {
                self.answer(&words, key, invocation.input)
            };
            Ok(Completed { termination: Termination::Exit(code), stdout, stderr: Vec::new() })
        }
    }

    fn check(fault: Fault) -> Result<(), SmokeError> {
        let runner = FakeMamark { fault, calls: Cell::new(0) };
        cli_checks(&runner, Path::new("mamark"), b"synthetic source")
    }

    #[test]
    fn a_conforming_binary_passes() {
        check(Fault::None).unwrap();
    }

    #[test]
    fn every_fault_of_the_binary_is_refused_for_its_own_reason() {
        let refused = |fault| check(fault).unwrap_err();
        let exit = |fault, expected_code| {
            let error = refused(fault);
            assert!(
                matches!(&error, SmokeError::ExitCode { expected, .. } if *expected == expected_code),
                "{fault:?}: {error}"
            );
        };
        exit(Fault::Crashes, SUCCESS);
        exit(Fault::DetectsAnyLabel, NOT_DETECTED);
        exit(Fault::DetectsWithAnyKey, NOT_DETECTED);
        exit(Fault::Overwrites, FAILURE);
        assert!(matches!(refused(Fault::WritesNoPng), SmokeError::NotPng));
        assert!(matches!(refused(Fault::KeepsMetadata), SmokeError::MetadataRetained));
        assert!(matches!(refused(Fault::ModifiesTheSource), SmokeError::OriginalModified));
        assert!(matches!(refused(Fault::PreviewDiffers), SmokeError::PreviewExportMismatch));
        assert!(matches!(refused(Fault::TalksOnBinaryOutput), SmokeError::BinaryOutput));
        assert!(matches!(refused(Fault::IgnoresTheEdge), SmokeError::PreviewSize { .. }));
        assert!(matches!(refused(Fault::ReportsNothingFound), SmokeError::NotDetected));
        assert!(matches!(refused(Fault::ReportsNoResult), SmokeError::NoDetectionResult));
    }
}
