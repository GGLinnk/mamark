import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A verification answered with something that is not a whole report. */
export class VerificationReportError extends MamarkError {
  constructor() {
    super(french.failures.incompleteReport);
  }
}
