import { french } from '../../text/french';
import type { EngineFailure } from './engine-failure';
import { ERROR_CODES, type ErrorName } from './error-codes';
import { MamarkError } from './mamark-error';

const NAMES_BY_CODE = new Map<number, ErrorName>(
  Object.entries(ERROR_CODES).map(([name, code]) => [code, name as ErrorName]),
);

/** An operation the engine or the application refused or failed, under the number of its cause. */
export class EngineRefusalError extends MamarkError {
  constructor(readonly failure: EngineFailure) {
    const name = NAMES_BY_CODE.get(failure.code);
    super(name ? french.failures.engine[name] : french.failures.unknownCode(failure.code, failure.message));
  }
}
