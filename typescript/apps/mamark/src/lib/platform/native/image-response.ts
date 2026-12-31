import { ImageResponseError } from '../../engine/error/image-response-error';
import { MAX_INPUT_BYTES } from '../../options/limits';

const MAXIMUM_BYTE_VALUE = 255;
const PNG_SIGNATURE = [137, 80, 78, 71, 13, 10, 26, 10];

/**
 * The PNG bytes of a command response.
 *
 * @remarks
 * Tauri delivers a raw response as a buffer or a byte array, depending on its IPC path.
 */
export function imageResponse(response: unknown): Uint8Array {
  let bytes: Uint8Array;
  if (response instanceof ArrayBuffer) bytes = new Uint8Array(response);
  else if (response instanceof Uint8Array) bytes = response;
  else if (Array.isArray(response)) {
    if (response.length > MAX_INPUT_BYTES) throw new ImageResponseError('too-large');
    for (const byte of response) {
      if (!Number.isInteger(byte) || byte < 0 || byte > MAXIMUM_BYTE_VALUE) {
        throw new ImageResponseError('byte-out-of-range');
      }
    }
    bytes = Uint8Array.from(response);
  } else throw new ImageResponseError('not-bytes');
  if (bytes.byteLength > MAX_INPUT_BYTES) throw new ImageResponseError('too-large');
  if (!PNG_SIGNATURE.every((byte, index) => bytes[index] === byte)) throw new ImageResponseError('not-png');
  return bytes;
}
