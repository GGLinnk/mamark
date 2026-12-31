import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A preview requested from a source that is closed, or that another image has replaced. */
export class PreviewSourceError extends MamarkError {
  constructor(readonly reason: 'disposed' | 'replaced') {
    super(french.failures.previewSource[reason]);
  }
}
