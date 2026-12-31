import { french } from '../../text/french';
import { MamarkError } from './mamark-error';

/**
 * The text shown for a failure.
 *
 * @remarks
 * An interface failure shows its French text.
 * Anything else was not foreseen: a French sentence says so, with what the failure reports.
 */
export function describeFailure(cause: unknown): string {
  return cause instanceof MamarkError ? cause.message : french.failures.unexpected(String(cause));
}
