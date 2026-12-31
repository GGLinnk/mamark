import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A part of a native request, or the whole frame, past its size limit. */
export class RequestTooLargeError extends MamarkError {
  constructor(readonly part: 'image' | 'font' | 'settings' | 'frame', readonly bytes: number, readonly limit: number) {
    super(french.failures.requestTooLarge[part]);
  }
}
