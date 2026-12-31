import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** The processing worker answered with the result of another kind of operation. */
export class WorkerResponseError extends MamarkError {
  constructor(readonly expected: 'render' | 'verification') {
    super(french.failures.workerResponse[expected]);
  }
}
