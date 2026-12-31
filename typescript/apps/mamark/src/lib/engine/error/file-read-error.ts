import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/** A chosen file that can no longer be read, typically moved or changed since it was chosen. */
export class FileReadError extends MamarkError {
  constructor(readonly part: 'image' | 'font', cause: unknown) {
    super(french.failures.fileRead[part], { cause });
  }
}
