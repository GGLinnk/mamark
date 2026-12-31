import { expect, test } from 'bun:test';
import { exportName } from '../../options/export-name';

test('export names do not contain path separators', () => {
  expect(exportName('../../identity.jpg')).not.toContain('/');
  expect(exportName('document.jpeg')).toBe('mamark-document.png');
});

test('a long name is cut between characters, so it can still be encoded', () => {
  // Each of these letters takes two UTF-16 units, so a cut by units falls inside one.
  const name = exportName(`a${'𠀋'.repeat(150)}.jpg`);
  expect(() => encodeURIComponent(name)).not.toThrow();
  expect(name).toBe(`mamark-a${'𠀋'.repeat(99)}.png`);
});
