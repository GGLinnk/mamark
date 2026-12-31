import { expect, test } from 'bun:test';
import { freshKey } from '../../options/secret-key';

test('keys are independent 256-bit random values', () => {
  const first = freshKey();
  expect(first).toMatch(/^[a-f0-9]{64}$/);
  expect(freshKey()).not.toBe(first);
});
