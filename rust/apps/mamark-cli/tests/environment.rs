//! Every argument has its `MAMARK_` variable, bounds can be moved and no secret is ever repeated.

mod support;

use support::{KEY, LABEL, Scratch, mamark, source};

const OTHER_KEY: &str = "another-synthetic-cli-secret-9876543210";

/// Long name of each argument a subcommand takes; its variable derives from it.
const ARGUMENTS: [(&str, &[&str]); 3] = [
    (
        "mark",
        &[
            "input",
            "output",
            "label",
            "opacity",
            "density",
            "font-size",
            "no-cross",
            "font",
            "max-font-bytes",
            "key",
            "no-invisible",
            "max-input-bytes",
            "max-pixels",
            "max-image-side",
            "max-decode-allocation-bytes",
        ],
    ),
    (
        "preview",
        &[
            "input",
            "output",
            "label",
            "opacity",
            "density",
            "font-size",
            "no-cross",
            "font",
            "max-font-bytes",
            "max-edge",
            "max-preview-edge",
            "max-input-bytes",
            "max-pixels",
            "max-image-side",
            "max-decode-allocation-bytes",
        ],
    ),
    (
        "verify",
        &[
            "input",
            "label",
            "key",
            "json",
            "max-input-bytes",
            "max-pixels",
            "max-image-side",
            "max-decode-allocation-bytes",
        ],
    ),
];

#[test]
fn help_shows_each_argument_with_its_variable_and_no_value() {
    for (subcommand, arguments) in ARGUMENTS {
        let output = mamark()
            .args([subcommand, "--help"])
            .env("MAMARK_LABEL", LABEL)
            .env("MAMARK_KEY", KEY)
            .output()
            .unwrap();
        assert_eq!(output.status.code(), Some(0));
        let help = String::from_utf8(output.stdout).unwrap();
        for argument in arguments {
            let variable = format!("MAMARK_{}", argument.to_uppercase().replace('-', "_"));
            assert!(help.contains(&format!("--{argument}")), "{subcommand} {argument}");
            assert!(help.contains(&format!("[env: {variable}")), "{subcommand} {variable}");
        }
        assert!(!help.contains(LABEL) && !help.contains(KEY), "{help}");
    }
}

#[test]
fn variables_supply_arguments_and_the_command_names_them_without_their_values() {
    let scratch = Scratch::new("environment");
    let output = scratch.file("visible.png");
    let run = mamark()
        .arg("mark")
        .env("MAMARK_INPUT", source())
        .env("MAMARK_OUTPUT", &output)
        .env("MAMARK_LABEL", LABEL)
        .env("MAMARK_NO_INVISIBLE", "1")
        .output()
        .unwrap();
    assert_eq!(run.status.code(), Some(0));
    let notices = String::from_utf8(run.stderr).unwrap();
    for name in ["MAMARK_INPUT", "MAMARK_OUTPUT", "MAMARK_LABEL", "MAMARK_NO_INVISIBLE"] {
        assert!(notices.contains(name), "{notices}");
    }
    assert!(!notices.contains(LABEL), "{notices}");
}

#[test]
fn a_key_that_differs_from_its_variable_is_reported_and_never_shown() {
    let scratch = Scratch::new("conflict");
    for (variable, differs) in [(OTHER_KEY, true), (KEY, false)] {
        let output = scratch.file(if differs { "differs.png" } else { "same.png" });
        let run = mamark()
            .args(["mark", "--label", LABEL, "--key", KEY, "--input"])
            .arg(source())
            .arg("--output")
            .arg(&output)
            .env("MAMARK_KEY", variable)
            .output()
            .unwrap();
        assert_eq!(run.status.code(), Some(0));
        let notices = String::from_utf8(run.stderr).unwrap();
        assert_eq!(notices.contains("--key and MAMARK_KEY differ"), differs, "{notices}");
        assert!(!notices.contains(KEY) && !notices.contains(OTHER_KEY), "{notices}");
        // The flag wins: the mark verifies with its value, not with the variable.
        let verified = mamark()
            .args(["verify", "--label", LABEL, "--key", KEY, "--input"])
            .arg(&output)
            .status()
            .unwrap();
        assert_eq!(verified.code(), Some(0));
    }
}

#[test]
fn a_bound_can_be_lowered_and_raised() {
    let scratch = Scratch::new("bounds");
    let run = |arguments: &[&str], name: &str| {
        mamark()
            .args(arguments)
            .args(["--label", LABEL, "--input"])
            .arg(source())
            .arg("--output")
            .arg(scratch.file(name))
            .output()
            .unwrap()
    };
    let lowered = run(&["mark", "--no-invisible", "--max-pixels", "100"], "lowered.png");
    assert_eq!(lowered.status.code(), Some(1));
    assert!(String::from_utf8(lowered.stderr).unwrap().contains("pixels"));

    let above = run(&["preview", "--max-edge", "5000"], "above.png");
    assert_eq!(above.status.code(), Some(1));
    let raised = run(&["preview", "--max-edge", "5000", "--max-preview-edge", "5000"], "ok.png");
    assert_eq!(raised.status.code(), Some(0));

    let font = run(&["preview", "--max-font-bytes", "4", "--font", "Cargo.toml"], "font.png");
    assert_eq!(font.status.code(), Some(1));
    assert!(String::from_utf8(font.stderr).unwrap().contains("font"));
}

/// A secret typed or set for any option, text or made of digits, comes back nowhere.
#[test]
fn no_option_echoes_the_value_it_is_given() {
    let scratch = Scratch::new("echo");
    // The last one passes the range of the small numbers.
    let secrets = [OTHER_KEY, "123456789012345678901234567890", "4567891"];
    let mut run = 0;
    for (subcommand, arguments) in ARGUMENTS {
        for (&argument, secret) in
            arguments.iter().flat_map(|name| secrets.map(|secret| (name, secret)))
        {
            for from_variable in [false, true] {
                run += 1;
                let mut command = mamark();
                command.arg(subcommand);
                // What the command needs, the option under test left out.
                let image = scratch.file(&format!("{run}.png"));
                let source = source();
                let needed = [
                    ("input", source.as_os_str()),
                    ("output", image.as_os_str()),
                    ("label", LABEL.as_ref()),
                    ("key", KEY.as_ref()),
                ];
                for (name, value) in needed {
                    if name != argument && arguments.contains(&name) {
                        command.arg(format!("--{name}")).arg(value);
                    }
                }
                if from_variable {
                    let variable = format!("MAMARK_{}", argument.to_uppercase().replace('-', "_"));
                    command.env(variable, secret);
                } else {
                    command.arg(format!("--{argument}={secret}"));
                }
                let output = command.current_dir(scratch.file("")).output().unwrap();
                for stream in [&output.stdout, &output.stderr] {
                    let text = String::from_utf8_lossy(stream);
                    // A rounded number would still give the digits away.
                    assert!(
                        !text.contains(secret) && !text.contains(&secret[..7]),
                        "{subcommand} {argument} variable {from_variable}: {text}"
                    );
                }
            }
        }
    }
}
