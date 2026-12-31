// Written by `cargo xtask bindings` from the Rust constants; do not edit.

/** Largest image accepted. */
export const MAX_INPUT_BYTES = 192 * 1024 * 1024;
/** Image formats the engine reads. */
export const ACCEPTED_IMAGE_TYPES = ['image/png', 'image/jpeg', 'image/webp'] as const;
/** Largest local font accepted. */
export const MAX_FONT_BYTES = 8 * 1024 * 1024;
/** Largest settings sent with a request, as JSON. */
export const MAX_OPTIONS_BYTES = 16 * 1024;
/** Longest label, in Unicode characters. */
export const MAX_LABEL_CHARACTERS = 240;
/** Length of the secret key of an invisible mark, in UTF-8 bytes. */
export const SECRET_KEY_BYTES = { minimum: 24, maximum: 1024 } as const;

/** Opacity of the visible layer, as a ratio. */
export const OPACITY = { minimum: 0.1, maximum: 0.8, default: 0.42 } as const;
/** Density levels of the stamp grid. */
export const DENSITY = { minimum: 1, maximum: 5, default: 3 } as const;
/** Font size, in source-image pixels. */
export const FONT_SIZE = { minimum: 14, maximum: 100, default: 32 } as const;

/** Ranges and defaults of the seeded variation: degrees for angles, ratios otherwise. */
export const APPEARANCE = {
  angle: { minimum: -80, maximum: 80, default: -23 },
  angle_jitter: { minimum: 0, maximum: 45, default: 4 },
  spacing_jitter: { minimum: 0, maximum: 0.5, default: 0.08 },
  size_jitter: { minimum: 0, maximum: 0.4, default: 0.04 },
  wave: { minimum: 0, maximum: 1, default: 0.035 },
  color_jitter: { minimum: 0, maximum: 1, default: 0.08 },
  opacity_jitter: { minimum: 0, maximum: 0.5, default: 0.05 },
} as const;
