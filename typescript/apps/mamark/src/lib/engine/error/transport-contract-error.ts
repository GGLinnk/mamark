import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** The native application describes a transport this interface does not speak. */
export class TransportContractError extends MamarkError {
  constructor(readonly reason: 'not-an-object' | 'version' | 'encoding') {
    super(french.failures.transportContract[reason]);
  }
}
