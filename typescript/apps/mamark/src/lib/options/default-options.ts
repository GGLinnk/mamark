import type { Appearance } from '../engine/appearance';
import type { MarkOptions } from '../engine/mark-options';
import { APPEARANCE, DENSITY, FONT_SIZE, OPACITY } from './limits';
import { freshKey } from './secret-key';

/** A random seed for the variation of the visible layer. */
export function freshSeed(): number {
  return crypto.getRandomValues(new Uint32Array(1))[0];
}

/** The default variation, with a seed of its own. */
export function defaultAppearance(): Appearance {
  return {
    seed: freshSeed(),
    angle: APPEARANCE.angle.default,
    angle_jitter: APPEARANCE.angle_jitter.default,
    spacing_jitter: APPEARANCE.spacing_jitter.default,
    size_jitter: APPEARANCE.size_jitter.default,
    wave: APPEARANCE.wave.default,
    color_jitter: APPEARANCE.color_jitter.default,
    opacity_jitter: APPEARANCE.opacity_jitter.default,
    vary_weight: false, vary_slant: false,
  };
}

/** The settings of a new session, with a new secret key. */
export function defaultOptions(): MarkOptions {
  return {
    label: "COPIE POUR [DESTINATAIRE] / VERIFICATION D'IDENTITE UNIQUEMENT",
    key: freshKey(), opacity: OPACITY.default, density: DENSITY.default, font_size: FONT_SIZE.default,
    crossed: true, invisible: true, appearance: defaultAppearance(),
  };
}
