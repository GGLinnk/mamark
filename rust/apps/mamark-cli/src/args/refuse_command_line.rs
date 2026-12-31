use clap::Error;
use clap::error::{ContextKind, ContextValue, ErrorKind};
use std::error::Error as _;

use super::constants::REFUSED_STATUS;

/// End the process on a command line the parser does not accept, or on a request for help.
///
/// A token in the wrong place can be the secret key, and the message of the parser quotes it.
/// The refusal names the declared arguments only, never a value that was typed.
pub fn refuse_command_line(error: Error) -> ! {
    // Help and the version are answers, which the parser writes and ends with status 0.
    if !error.use_stderr() {
        error.exit()
    }
    // A command line without a subcommand is answered with the help, which holds no typed value.
    // It is a refusal all the same: the parser would end it with status 2.
    if error.kind() == ErrorKind::DisplayHelpOnMissingArgumentOrSubcommand {
        // A message that cannot be written leaves the status to tell of the refusal.
        let _ = error.print();
        std::process::exit(REFUSED_STATUS)
    }
    eprintln!("error: {}", refusal(&error));
    if let Some(ContextValue::StyledStr(usage)) = error.get(ContextKind::Usage) {
        eprintln!("\n{usage}");
    }
    eprintln!("\nFor more information, try '--help'.");
    std::process::exit(REFUSED_STATUS)
}

/// Why the command line is refused, without any of the text typed on it.
fn refusal(error: &Error) -> String {
    // Outside an unrecognised token, these contexts hold names the program declares.
    let named = |kind: ContextKind| match error.get(kind) {
        Some(ContextValue::String(name)) => name.clone(),
        Some(ContextValue::Strings(names)) => names.join(", "),
        _ => "an argument".to_owned(),
    };
    let argument = || named(ContextKind::InvalidArg);
    match error.kind() {
        ErrorKind::UnknownArgument => unrecognised("an argument"),
        ErrorKind::InvalidSubcommand => unrecognised("a subcommand"),
        // The parser reports an option left without its value as an invalid empty one.
        ErrorKind::InvalidValue if named(ContextKind::InvalidValue).is_empty() => {
            format!("{} needs a value", argument())
        }
        ErrorKind::InvalidValue => format!("a value of {} is not one it accepts", argument()),
        ErrorKind::ValueValidation => match error.source() {
            // A value parser declared here never quotes the value, unlike a ranged one of clap.
            Some(cause) => format!("the value of {} is refused: {cause}", argument()),
            None => format!("the value of {} is refused", argument()),
        },
        ErrorKind::TooManyValues => format!("{} takes no further value", argument()),
        ErrorKind::TooFewValues => format!("{} lacks values", argument()),
        ErrorKind::WrongNumberOfValues => {
            format!("{} is given the wrong number of values", argument())
        }
        ErrorKind::NoEquals => format!("{} needs '=' before its value", argument()),
        // The parser reports an option given twice as in conflict with itself.
        ErrorKind::ArgumentConflict if argument() == named(ContextKind::PriorArg) => {
            format!("{} is given more than once", argument())
        }
        ErrorKind::ArgumentConflict => {
            format!("{} cannot be used with {}", argument(), named(ContextKind::PriorArg))
        }
        ErrorKind::MissingRequiredArgument => {
            format!("required arguments are missing: {}", argument())
        }
        ErrorKind::MissingSubcommand => "a subcommand is missing".to_owned(),
        ErrorKind::InvalidUtf8 => "an argument is not valid Unicode".to_owned(),
        kind => format!("the command line is refused ({kind:?})"),
    }
}

/// The refusal of a token the program declares nothing for.
fn unrecognised(what: &str) -> String {
    format!("{what} is not recognised\nIt is not repeated here, as it may be a secret.")
}
