import type { MarkOptions } from '../engine/mark-options';
import { MAX_LABEL_CHARACTERS, SECRET_KEY_BYTES } from './limits';

/** Whether trimming leaves nothing of the label, which the interface then treats as missing. */
export function blankLabel(label: string): boolean {
  return !label.trim();
}

/**
 * Whether the label, and the key where an invisible mark needs one, pass the checks made before a request.
 *
 * @remarks
 * The engine has the last word: it counts some characters as blank that these checks accept.
 */
export function validIdentity(options: MarkOptions, verifying: boolean): boolean {
  const length = new TextEncoder().encode(options.key).length;
  return !blankLabel(options.label) && Array.from(options.label).length <= MAX_LABEL_CHARACTERS
    && (!(verifying || options.invisible)
      || (length >= SECRET_KEY_BYTES.minimum && length <= SECRET_KEY_BYTES.maximum));
}
