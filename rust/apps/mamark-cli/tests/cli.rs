//! Behaviour of the `mamark` command line, observed through the built binary.

mod support;

use std::{
    io::Write,
    path::Path,
    process::{Output, Stdio},
};
use support::{KEY, LABEL, Scratch, mamark, source};

const PNG_SIGNATURE: &[u8] = b"\x89PNG\r\n\x1a\n";

fn mark(input: &Path, output: &Path) -> Output {
    mamark()
        .args(["mark", "--label", LABEL, "--key", KEY, "--input"])
        .arg(input)
        .arg("--output")
        .arg(output)
        .output()
        .unwrap()
}

fn verify(input: &Path, label: &str) -> Output {
    mamark()
        .args(["verify", "--json", "--label", label, "--key", KEY, "--input"])
        .arg(input)
        .output()
        .unwrap()
}

fn assert_never_discloses_the_key(output: &Output) {
    assert!(!String::from_utf8_lossy(&output.stdout).contains(KEY));
    assert!(!String::from_utf8_lossy(&output.stderr).contains(KEY));
}

#[test]
fn verify_exits_0_for_the_marked_identity_and_2_otherwise() {
    let scratch = Scratch::new("verify");
    let marked = scratch.file("marked.png");
    let output = mark(&source(), &marked);
    assert_eq!(output.status.code(), Some(0));
    assert_never_discloses_the_key(&output);

    let detected = verify(&marked, LABEL);
    assert_eq!(detected.status.code(), Some(0));
    let report: serde_json::Value = serde_json::from_slice(&detected.stdout).unwrap();
    assert_eq!(report["detected"], true);
    for field in ["matching_bits", "total_bits", "matching_carriers", "carriers"] {
        assert!(report[field].is_number(), "{field}");
    }

    assert_eq!(verify(&marked, "SOMEONE ELSE").status.code(), Some(2));
    assert_eq!(verify(&source(), LABEL).status.code(), Some(2));
}

#[test]
fn a_processing_error_exits_1_and_creates_nothing() {
    let scratch = Scratch::new("error");
    let output = scratch.file("marked.png");
    let without_key = mamark()
        .args(["mark", "--label", LABEL, "--input"])
        .arg(source())
        .arg("--output")
        .arg(&output)
        .output()
        .unwrap();
    assert_eq!(without_key.status.code(), Some(1));
    assert!(!output.exists());

    let not_an_image = scratch.file("not-an-image.png");
    std::fs::write(&not_an_image, b"plain text").unwrap();
    let refused = mark(&not_an_image, &output);
    assert_eq!(refused.status.code(), Some(1));
    assert_never_discloses_the_key(&refused);
    assert!(!output.exists());
}

#[test]
fn an_existing_or_non_png_output_is_refused() {
    let scratch = Scratch::new("output");
    let existing = scratch.file("existing.png");
    std::fs::write(&existing, b"keep me").unwrap();
    assert_eq!(mark(&source(), &existing).status.code(), Some(1));
    assert_eq!(std::fs::read(&existing).unwrap(), b"keep me");

    let other_extension = scratch.file("marked.jpg");
    assert_eq!(mark(&source(), &other_extension).status.code(), Some(1));
    assert!(!other_extension.exists());
}

#[test]
fn preview_and_visible_only_marking_need_no_key() {
    let scratch = Scratch::new("visible");
    let preview = scratch.file("preview.png");
    let visible = scratch.file("visible.png");
    for (arguments, output) in [
        (vec!["preview", "--max-edge", "100"], &preview),
        (vec!["mark", "--no-invisible"], &visible),
    ] {
        let status = mamark()
            .args(arguments)
            .args(["--label", LABEL, "--input"])
            .arg(source())
            .arg("--output")
            .arg(output)
            .status()
            .unwrap();
        assert_eq!(status.code(), Some(0));
        assert!(std::fs::read(output).unwrap().starts_with(PNG_SIGNATURE));
    }
    assert_eq!(verify(&visible, LABEL).status.code(), Some(2));
}

#[test]
fn a_dash_streams_the_image_through_standard_input_and_output() {
    let mut child = mamark()
        .args(["mark", "--no-invisible", "--label", LABEL, "--input", "-", "--output", "-"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .unwrap();
    child.stdin.take().unwrap().write_all(&std::fs::read(source()).unwrap()).unwrap();
    let output = child.wait_with_output().unwrap();
    assert_eq!(output.status.code(), Some(0));
    assert!(output.stdout.starts_with(PNG_SIGNATURE));
}

#[test]
fn the_image_and_the_font_cannot_both_come_from_standard_input() {
    let output = mamark()
        .args(["mark", "--no-invisible", "--label", LABEL])
        .args(["--input", "-", "--font", "-", "--output", "-"])
        .stdin(Stdio::null())
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    assert!(output.stdout.is_empty());
}

#[test]
fn each_refused_file_has_its_own_message() {
    let scratch = Scratch::new("messages");
    let existing = scratch.file("existing.png");
    std::fs::write(&existing, b"keep me").unwrap();
    let message = |output: Output| {
        assert_eq!(output.status.code(), Some(1));
        String::from_utf8(output.stderr).unwrap()
    };
    assert!(message(mark(&source(), &existing)).contains("already exists"));
    let missing_folder = scratch.file("missing").join("marked.png");
    assert!(message(mark(&source(), &missing_folder)).contains("Cannot create the output file"));
    let output = scratch.file("marked.png");
    assert!(message(mark(&scratch.file("absent.png"), &output)).contains("Cannot open the image"));
    let font = mamark()
        .args(["mark", "--no-invisible", "--label", LABEL, "--input"])
        .arg(source())
        .arg("--output")
        .arg(&output)
        .arg("--font")
        .arg(scratch.file("absent.ttf"))
        .output()
        .unwrap();
    assert!(message(font).contains("Cannot open the font"));
}

#[test]
fn a_refused_command_line_never_passes_for_a_mark_that_is_not_there() {
    // Status 2 is how `verify` reports an image without the mark, so nothing else may use it.
    // One command line for each kind of refusal the parser makes.
    let preview = ["preview", "-i", "a", "-o", "b", "--label", LABEL];
    let edge = |value: &'static str| [&preview[..], &["--max-edge", value]].concat();
    let refused = [
        vec![],
        vec!["mark"],
        vec!["unknown"],
        vec!["help", "unknown"],
        vec!["verify", "--input", "image.png", "--lable", LABEL],
        vec!["verify", "--input", "image.png"],
        vec!["mark", "--label"],
        vec!["mark", "--key", KEY, "--key", KEY],
        vec!["mark", "--no-invisible=yes"],
        edge("none"),
        edge("-1"),
    ];
    for arguments in refused {
        let output = mamark().args(&arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{arguments:?}");
    }
    let unreadable = mamark().args(preview).env("MAMARK_NO_CROSS", "maybe").output().unwrap();
    assert_eq!(unreadable.status.code(), Some(1));
    let answered = [vec!["--help"], vec!["--version"], vec!["help"], vec!["verify", "--help"]];
    for arguments in answered {
        let output = mamark().args(&arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(0), "{arguments:?}");
    }
}

#[test]
fn an_argument_that_is_not_unicode_is_refused_like_any_other() {
    #[cfg(windows)]
    let broken = {
        use std::os::windows::ffi::OsStringExt;
        // A surrogate half alone is not text.
        std::ffi::OsString::from_wide(&[0xD800])
    };
    #[cfg(unix)]
    let broken = {
        use std::os::unix::ffi::OsStringExt;
        std::ffi::OsString::from_vec(vec![0xFF])
    };
    let output = mamark().args(["mark", "--label"]).arg(broken).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
}

#[test]
fn a_stray_token_is_refused_without_being_repeated() {
    // A key typed where the command line expects nothing: as an argument, then as the subcommand.
    for (arguments, refused) in [
        (vec!["mark", "--label", LABEL, KEY], "an argument is not recognised"),
        (vec![KEY], "a subcommand is not recognised"),
    ] {
        let output = mamark().args(&arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{arguments:?}");
        assert_never_discloses_the_key(&output);
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(refused), "{message}");
        assert!(message.contains("not repeated") && message.contains("Usage:"), "{message}");
    }
}

#[test]
fn a_value_typed_on_a_refused_command_line_is_never_repeated() {
    // A key typed as the value of a flag, or of a setting that cannot take it.
    let flag = format!("--no-invisible={KEY}");
    let report = format!("--json={KEY}");
    let cases = [
        (vec!["mark", &flag], "--no-invisible"),
        (vec!["verify", &report], "--json"),
        (vec!["mark", "--density", KEY], "--density"),
        (vec!["mark", "--max-pixels", KEY], "--max-pixels"),
        (vec!["preview", "--max-edge", KEY], "--max-edge"),
        (vec!["mark", "--key", KEY, "--key", KEY], "--key"),
    ];
    for (arguments, named) in cases {
        let output = mamark().args(&arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{arguments:?}");
        assert_never_discloses_the_key(&output);
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(named) && message.contains("--help"), "{message}");
    }
}

#[test]
fn a_number_the_engine_refuses_is_not_repeated() {
    // A secret made of digits is a number too: it must not come back, even rounded.
    let digits = "123456789012345678901234567890";
    let scratch = Scratch::new("refused-number");
    let output = mamark()
        .args(["mark", "--no-invisible", "--label", LABEL, "--opacity", digits, "--input"])
        .arg(source())
        .arg("--output")
        .arg(scratch.file("never.png"))
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    assert!(message.contains("opacity") && !message.contains("1234567"), "{message}");
}

#[test]
fn a_preview_edge_of_zero_is_refused_with_the_bounds_in_force() {
    let scratch = Scratch::new("zero-edge");
    for (bound, named) in [(None, "1 to 4096"), (Some("9000"), "1 to 9000")] {
        let mut command = mamark();
        command
            .args(["preview", "--label", LABEL, "--max-edge", "0", "--input"])
            .arg(source())
            .arg("--output")
            .arg(scratch.file("never.png"));
        if let Some(bound) = bound {
            command.args(["--max-preview-edge", bound]);
        }
        let output = command.output().unwrap();
        assert_eq!(output.status.code(), Some(1));
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains("the preview edge is outside") && message.contains(named));
    }
}

#[test]
fn a_refused_font_says_why_in_words() {
    let scratch = Scratch::new("font-cause");
    let font = scratch.file("synthetic.ttf");
    std::fs::write(&font, b"not a font, only synthetic text").unwrap();
    let output = mamark()
        .args(["mark", "--no-invisible", "--label", LABEL, "--input"])
        .arg(source())
        .arg("--output")
        .arg(scratch.file("never.png"))
        .arg("--font")
        .arg(&font)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(1));
    let message = String::from_utf8_lossy(&output.stderr);
    let ending = message.trim_end();
    assert!(ending.ends_with(": its bytes cannot be parsed as a font"), "{message}");
}

#[test]
fn each_cause_of_a_refused_command_line_has_its_own_words() {
    let preview = ["preview", "-i", "a", "-o", "b", "--label", LABEL];
    let with = |more: &[&'static str]| [&preview[..], more].concat();
    let cases = [
        (vec!["mark", "--label"], "needs a value"),
        (vec!["mark", "--key", KEY, "--key", KEY], "is given more than once"),
        (with(&["--density", "many"]), "invalid digit found in string"),
        (with(&["--density", ""]), "cannot parse integer from empty string"),
        (with(&["--density", "456"]), "number too large to fit in target type"),
        (with(&["--font-size", "5000000000"]), "number too large to fit in target type"),
        (with(&["--opacity", "half"]), "invalid float literal"),
    ];
    for (arguments, cause) in cases {
        let output = mamark().args(&arguments).output().unwrap();
        assert_eq!(output.status.code(), Some(1), "{arguments:?}");
        let message = String::from_utf8_lossy(&output.stderr);
        assert!(message.contains(cause), "{arguments:?}: {message}");
        assert_never_discloses_the_key(&output);
    }
    let run = mamark().args(preview).env("MAMARK_NO_CROSS", "maybe").output().unwrap();
    let message = String::from_utf8_lossy(&run.stderr);
    assert!(message.contains("value was not a boolean"), "{message}");
}
