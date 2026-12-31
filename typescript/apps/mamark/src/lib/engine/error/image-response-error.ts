import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A native response that is not an acceptable PNG image. */
export class ImageResponseError extends MamarkError {
  constructor(readonly reason: 'too-large' | 'not-bytes' | 'byte-out-of-range' | 'not-png') {
    super(french.failures.imageResponse[reason]);
  }
}
