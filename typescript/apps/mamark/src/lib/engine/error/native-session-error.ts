import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A prepared preview session that cannot be used. */
export class NativeSessionError extends MamarkError {
  constructor(readonly reason: 'invalid-identifier' | 'closed') {
    super(french.failures.nativeSession[reason]);
  }
}
