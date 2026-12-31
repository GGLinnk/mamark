import { expect, test } from 'bun:test';
import { defaultOptions } from '../../options/default-options';
import { validIdentity } from '../../options/identity-validation';
import { APPEARANCE, DENSITY, FONT_SIZE, OPACITY } from '../../options/limits';

/** Largest share of its range a variation may take and still count as subtle. */
const SUBTLE_SHARE = 0.2;
const VARIATIONS = ['angle_jitter', 'spacing_jitter', 'size_jitter', 'wave', 'color_jitter', 'opacity_jitter'] as const;

test('application defaults vary per copy but carry an explicit reproducible seed', () => {
  const first = defaultOptions();
  const second = defaultOptions();
  expect(first.appearance).toBeDefined();
  expect(first.appearance!.seed).toBeInteger();
  expect(second.appearance!.seed).not.toBe(first.appearance!.seed);
  expect(JSON.parse(JSON.stringify(first)).appearance).toEqual(first.appearance);
});

test('default variations stay subtle, and font changes are opt-in', () => {
  const appearance = defaultOptions().appearance!;
  for (const variation of VARIATIONS) {
    const { minimum, maximum } = APPEARANCE[variation];
    expect(appearance[variation]).toBeGreaterThan(minimum);
    expect(appearance[variation] - minimum).toBeLessThanOrEqual((maximum - minimum) * SUBTLE_SHARE);
  }
  expect(appearance.vary_weight).toBe(false);
  expect(appearance.vary_slant).toBe(false);
});

test('a new session can mark at once with settings inside the engine ranges', () => {
  const options = defaultOptions();
  expect(validIdentity(options, false)).toBe(true);
  const settings = [[options.opacity, OPACITY], [options.density, DENSITY], [options.font_size, FONT_SIZE]] as const;
  for (const [value, range] of settings) {
    expect(value).toBeGreaterThanOrEqual(range.minimum);
    expect(value).toBeLessThanOrEqual(range.maximum);
  }
});
