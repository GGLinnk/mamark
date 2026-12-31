import type { Appearance } from './appearance';

/** The settings of a protected export, as the engine reads them. */
export interface MarkOptions {
  /** The visible text, which the invisible mark is bound to. */
  label: string;
  /** The secret of the invisible mark, ignored without one. */
  key: string;
  /** Opacity of the visible layer, as a ratio. */
  opacity: number;
  /** Density level of the stamp grid. */
  density: number;
  /** In source-image pixels. */
  font_size: number;
  /** Draws crossing stamps and diagonals. */
  crossed: boolean;
  /** Adds the invisible mark. */
  invisible: boolean;
  /** The seeded variation, absent for the uniform layout. */
  appearance?: Appearance;
}
