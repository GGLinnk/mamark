import { expect, test } from 'bun:test';
import { startOnce } from '../../platform/start-once';

test('a start is kept once it succeeds, and tried again after it fails', async () => {
  let attempts = 0;
  const start = startOnce(async () => {
    if (++attempts === 1) throw new Error('synthetic start failure');
    return attempts;
  });
  await expect(start()).rejects.toThrow('synthetic start failure');
  const [first, second] = await Promise.all([start(), start()]);
  expect([first, second, await start()]).toEqual([2, 2, 2]);
  expect(attempts).toBe(2);
});
