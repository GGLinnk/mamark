import { expect, test } from 'bun:test';
import { defaultOptions } from '../../options/default-options';
import { validIdentity } from '../../options/identity-validation';

test('visible-only mode does not require a secret', () => {
  const options = { ...defaultOptions(), invisible: false, key: '' };
  expect(validIdentity(options, false)).toBe(true);
  expect(validIdentity(options, true)).toBe(false);
});
