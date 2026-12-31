use mamark_core::{
    Appearance, AppearanceSetting, DENSITY_RANGE, Density, FONT_SIZE_RANGE, FontSize,
    MAX_FONT_BYTES, MAX_INPUT_BYTES, MAXIMUM_LABEL_CHARACTERS, OPACITY_RANGE, Opacity,
    SECRET_KEY_BYTES, input_media_types,
};
use mamark_request::MAX_OPTIONS_BYTES;

use super::constants::{KIBIBYTE, MEBIBYTE, NOTICE};

/// TypeScript of the bounds and defaults of a request.
pub fn limits() -> String {
    let types: Vec<String> = input_media_types().map(|kind| format!("'{kind}'")).collect();
    let appearance = Appearance::default();
    let settings: String = AppearanceSetting::ALL
        .into_iter()
        .map(|setting| {
            let (minimum, maximum) = setting.range().into_inner();
            let default = appearance.value(setting);
            format!(
                "  {setting}: {{ minimum: {minimum}, maximum: {maximum}, default: {default} }},\n"
            )
        })
        .collect();
    let input = size(MAX_INPUT_BYTES);
    let font = size(MAX_FONT_BYTES);
    let options = size(MAX_OPTIONS_BYTES);
    let types = types.join(", ");
    let label = MAXIMUM_LABEL_CHARACTERS;
    let (key_minimum, key_maximum) = SECRET_KEY_BYTES.into_inner();
    let (opacity_minimum, opacity_maximum) = OPACITY_RANGE.into_inner();
    let opacity = Opacity::default().value();
    let (density_minimum, density_maximum) = DENSITY_RANGE.into_inner();
    let density = Density::default().value();
    let (size_minimum, size_maximum) = FONT_SIZE_RANGE.into_inner();
    let font_size = FontSize::default().value();
    format!(
        "{NOTICE}

/** Largest image accepted. */
export const MAX_INPUT_BYTES = {input};
/** Image formats the engine reads. */
export const ACCEPTED_IMAGE_TYPES = [{types}] as const;
/** Largest local font accepted. */
export const MAX_FONT_BYTES = {font};
/** Largest settings sent with a request, as JSON. */
export const MAX_OPTIONS_BYTES = {options};
/** Longest label, in Unicode characters. */
export const MAX_LABEL_CHARACTERS = {label};
/** Length of the secret key of an invisible mark, in UTF-8 bytes. */
export const SECRET_KEY_BYTES = {{ minimum: {key_minimum}, maximum: {key_maximum} }} as const;

/** Opacity of the visible layer, as a ratio. */
export const OPACITY = {{ minimum: {opacity_minimum}, maximum: {opacity_maximum}, default: {opacity} }} as const;
/** Density levels of the stamp grid. */
export const DENSITY = {{ minimum: {density_minimum}, maximum: {density_maximum}, default: {density} }} as const;
/** Font size, in source-image pixels. */
export const FONT_SIZE = {{ minimum: {size_minimum}, maximum: {size_maximum}, default: {font_size} }} as const;

/** Ranges and defaults of the seeded variation: degrees for angles, ratios otherwise. */
export const APPEARANCE = {{
{settings}}} as const;
"
    )
}

/// A number of bytes as the product a reader recognises.
fn size(bytes: usize) -> String {
    if bytes.is_multiple_of(MEBIBYTE) {
        format!("{} * 1024 * 1024", bytes / MEBIBYTE)
    } else if bytes.is_multiple_of(KIBIBYTE) {
        format!("{} * 1024", bytes / KIBIBYTE)
    } else {
        bytes.to_string()
    }
}
