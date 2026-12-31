/**
 * The seeded variation of the visible layer.
 *
 * @remarks
 * Angles are in degrees.
 * The jitters, the wave and the colour change are ratios.
 */
export interface Appearance {
  /** The same seed draws the same composition. */
  seed: number;
  /** Rotation of the stamps. */
  angle: number;
  /** Largest random rotation added to a stamp. */
  angle_jitter: number;
  /** Largest random shift, relative to the grid stride. */
  spacing_jitter: number;
  /** Largest random size change, relative to the font size. */
  size_jitter: number;
  /** Amplitude of the baseline wave, in font sizes. */
  wave: number;
  /** Random colour change of each stamp. */
  color_jitter: number;
  /** Largest random opacity change, relative to the opacity. */
  opacity_jitter: number;
  /** Draws some characters heavier. */
  vary_weight: boolean;
  /** Slants some characters. */
  vary_slant: boolean;
}
