import type { Identity } from './identity';
import type { MarkOptions } from './mark-options';
import type { PreviewOptions } from './preview-options';
import type { PreviewSession } from './preview-session';
import type { SaveResult } from './save-result';
import type { Verification } from './verification';

/** What every platform does with an image. */
interface EngineOperations {
  /** Which engine runs, as the header tells the user. */
  readonly kind: 'web' | 'native';
  /** The protected export as PNG bytes; an empty font selects the built-in one. */
  mark(image: ArrayBuffer, options: MarkOptions, font: ArrayBuffer): Promise<Uint8Array>;
  /** Looks for the invisible mark of this identity. */
  verify(image: ArrayBuffer, identity: Identity): Promise<Verification>;
  /** Gives the PNG to the user under this file name. */
  save(image: Uint8Array, name: string): Promise<SaveResult>;
  /** Stops pending work. */
  dispose(): void;
}

/** Previews rendered from an image the platform keeps prepared. */
export interface PreparedPreviews {
  preparePreview(image: ArrayBuffer, font: ArrayBuffer, maxEdge: number): Promise<PreviewSession>;
}

/** Previews rendered from the whole image on every call. */
export interface ExactPreviews {
  preview(image: ArrayBuffer, options: PreviewOptions, font: ArrayBuffer): Promise<Uint8Array>;
}

/** A platform previews in one of two ways. */
export type PreviewEngine = PreparedPreviews | ExactPreviews;

/** The image processing of one platform. */
export type Engine = EngineOperations & PreviewEngine;
