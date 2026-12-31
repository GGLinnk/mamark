#ifndef MAMARK_H
#define MAMARK_H
#include <stddef.h>
#include <stdint.h>
#ifdef __cplusplus
extern "C" {
#endif

/*
 * ABI version 1.
 * Nonempty input pointers must remain readable and unmodified during the call.
 * JSON inputs and result buffers do not need a NUL terminator.
 * Every result buffer is owned by Mamark: release it with mamark_buffer_free.
 * Never call free or delete[] on it, and never release copies of the same buffer.
 * Status: 0 success, 1 refused or failed request, 2 contained Rust panic.
 * Invalid pointers and allocation failure cannot be recovered by this ABI.
 */
typedef struct { uint8_t *data; size_t len; } MamarkBuffer;
typedef struct { int32_t status; MamarkBuffer buffer; } MamarkResult;

/*
 * Cause of a failure, as mamark_last_error_code returns it.
 * A published number never changes its meaning, and later versions may add numbers.
 */
typedef enum {
  MAMARK_ERROR_NONE = 0,
  MAMARK_ERROR_INTERNAL = 1,
  MAMARK_ERROR_NULL_INPUT = 101,
  MAMARK_ERROR_OPTIONS_TOO_LARGE = 102,
  MAMARK_ERROR_UNREADABLE_OPTIONS = 103,
  MAMARK_ERROR_UNWRITABLE_RESULT = 104,
  MAMARK_ERROR_BLANK_LABEL = 201,
  MAMARK_ERROR_LABEL_TOO_LONG = 202,
  MAMARK_ERROR_MISSING_KEY = 203,
  MAMARK_ERROR_KEY_TOO_SHORT = 204,
  MAMARK_ERROR_KEY_TOO_LONG = 205,
  MAMARK_ERROR_OPACITY_OUT_OF_RANGE = 206,
  MAMARK_ERROR_DENSITY_OUT_OF_RANGE = 207,
  MAMARK_ERROR_FONT_SIZE_OUT_OF_RANGE = 208,
  MAMARK_ERROR_APPEARANCE_OUT_OF_RANGE = 209,
  MAMARK_ERROR_NO_PREVIEW_EDGE = 210,
  MAMARK_ERROR_PREVIEW_EDGE_OUT_OF_RANGE = 211,
  MAMARK_ERROR_IMAGE_TOO_LARGE = 301,
  MAMARK_ERROR_UNREADABLE_IMAGE = 302,
  MAMARK_ERROR_UNSUPPORTED_FORMAT = 303,
  MAMARK_ERROR_DAMAGED_IMAGE = 304,
  MAMARK_ERROR_TOO_MANY_PIXELS = 305,
  MAMARK_ERROR_NO_PIXELS = 306,
  MAMARK_ERROR_IMAGE_TOO_SMALL = 307,
  MAMARK_ERROR_UNWRITABLE_IMAGE = 308,
  MAMARK_ERROR_SIDE_TOO_LONG = 309,
  MAMARK_ERROR_DECODING_TOO_LARGE = 310,
  MAMARK_ERROR_SIDE_NOT_RENDERABLE = 311,
  MAMARK_ERROR_FONT_TOO_LARGE = 401,
  MAMARK_ERROR_INVALID_FONT = 402,
  MAMARK_ERROR_SESSION_EDGE_OUT_OF_RANGE = 501,
  MAMARK_ERROR_SESSION_EDGE_MISMATCH = 502
} MamarkErrorCode;

uint32_t mamark_abi_version(void);

/*
 * Cause of the last mamark_mark, mamark_preview or mamark_verify of the calling thread.
 * MAMARK_ERROR_NONE after a success or before any call.
 */
int32_t mamark_last_error_code(void);

/*
 * Success is a protected PNG, failure a UTF-8 message.
 * Options: label, key, opacity, density, font_size, crossed, invisible, appearance.
 */
MamarkResult mamark_mark(const uint8_t *input, size_t input_len,
                         const uint8_t *options_json, size_t options_len,
                         const uint8_t *font, size_t font_len);

/*
 * Visible-only PNG.
 * Options: label, opacity, density, font_size, crossed, max_edge, appearance.
 * No key or invisible flag is accepted.
 */
MamarkResult mamark_preview(const uint8_t *input, size_t input_len,
                            const uint8_t *options_json, size_t options_len,
                            const uint8_t *font, size_t font_len);

/* Success is the verification JSON; the identity JSON holds label and key. */
MamarkResult mamark_verify(const uint8_t *input, size_t input_len,
                           const uint8_t *identity_json, size_t identity_len);

/* Resets the struct to {NULL, 0}; releasing a reset struct again is safe. */
void mamark_buffer_free(MamarkBuffer *buffer);
#ifdef __cplusplus
}
#endif
#endif
