import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A failure of the engine or its platform that comes with no cause number. */
export class EngineFaultError extends MamarkError {
  constructor(readonly detail: string) {
    super(french.failures.unexpected(detail));
  }
}
