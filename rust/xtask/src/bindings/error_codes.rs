use mamark_request::{ApplicationErrorCode, ErrorCode, FailureCode};

use super::constants::NOTICE;

/// TypeScript of the number of every cause the interface can be told.
pub fn error_codes() -> String {
    let shared = ErrorCode::ALL.iter().map(|code| (code.name(), code.number()));
    let application = ApplicationErrorCode::ALL.iter().map(|code| (code.name(), code.number()));
    let entries: String =
        shared.chain(application).map(|(name, number)| format!("  {name}: {number},\n")).collect();
    format!(
        "{NOTICE}

/** Number of each cause that the engine, its WASM package and the application report, by name. */
export const ERROR_CODES = {{
{entries}}} as const;

/** The name of a cause. */
export type ErrorName = keyof typeof ERROR_CODES;
"
    )
}
