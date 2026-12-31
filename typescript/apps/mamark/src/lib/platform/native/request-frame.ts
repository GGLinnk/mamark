import type { Identity } from '../../engine/identity';
import type { MarkOptions } from '../../engine/mark-options';
import { RequestTooLargeError } from '../../engine/error/request-too-large-error';
import { MAX_FONT_BYTES, MAX_INPUT_BYTES, MAX_OPTIONS_BYTES } from '../../options/limits';
import { FRAME_HEADER_BYTES, FRAME_MAGIC } from './protocol';

const MAGIC = new TextEncoder().encode(FRAME_MAGIC);
const JSON_LENGTH_OFFSET = MAGIC.length;
const FONT_LENGTH_OFFSET = JSON_LENGTH_OFFSET + Uint32Array.BYTES_PER_ELEMENT;

/** Largest request frame the settings, a font and an image can fill. */
export const MAX_FRAME_BYTES = FRAME_HEADER_BYTES + MAX_OPTIONS_BYTES + MAX_FONT_BYTES + MAX_INPUT_BYTES;

/**
 * The frame of a native request.
 *
 * @remarks
 * MAM1 | JSON length LE32 | font length LE32 | JSON | font | image.
 */
export function requestFrame(
  image: ArrayBuffer,
  options: MarkOptions | Identity | { max_edge: number },
  font = new ArrayBuffer(0),
): ArrayBuffer {
  const json = new TextEncoder().encode(JSON.stringify(options));
  if (image.byteLength > MAX_INPUT_BYTES) throw new RequestTooLargeError('image', image.byteLength, MAX_INPUT_BYTES);
  if (font.byteLength > MAX_FONT_BYTES) throw new RequestTooLargeError('font', font.byteLength, MAX_FONT_BYTES);
  if (json.byteLength > MAX_OPTIONS_BYTES) {
    throw new RequestTooLargeError('settings', json.byteLength, MAX_OPTIONS_BYTES);
  }
  const frame = new Uint8Array(FRAME_HEADER_BYTES + json.byteLength + font.byteLength + image.byteLength);
  frame.set(MAGIC);
  const header = new DataView(frame.buffer);
  header.setUint32(JSON_LENGTH_OFFSET, json.byteLength, true);
  header.setUint32(FONT_LENGTH_OFFSET, font.byteLength, true);
  frame.set(json, FRAME_HEADER_BYTES);
  frame.set(new Uint8Array(font), FRAME_HEADER_BYTES + json.byteLength);
  frame.set(new Uint8Array(image), FRAME_HEADER_BYTES + json.byteLength + font.byteLength);
  return frame.buffer;
}
