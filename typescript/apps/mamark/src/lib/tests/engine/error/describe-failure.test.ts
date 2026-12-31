import { expect, test } from 'bun:test';
import { describeFailure } from '../../../engine/error/describe-failure';
import { PreviewSourceError } from '../../../engine/error/preview-source-error';
import { french } from '../../../text/french';

test('an interface failure shows its text alone', () => {
  expect(describeFailure(new PreviewSourceError('disposed'))).toBe('Prévisualisation fermée.');
});

test('no other failure is shown without a French sentence around what it reports', () => {
  for (const cause of ['a rejection', new RangeError('out of memory')]) {
    expect(describeFailure(cause)).toBe(french.failures.unexpected(String(cause)));
  }
});
