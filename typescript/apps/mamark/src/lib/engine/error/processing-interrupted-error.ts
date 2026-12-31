import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A pending operation that will receive no answer from the processing worker. */
export class ProcessingInterruptedError extends MamarkError {
  constructor(readonly reason: 'requested' | 'worker-failed' | 'undecodable-message') {
    super(french.failures.interrupted[reason]);
  }
}
