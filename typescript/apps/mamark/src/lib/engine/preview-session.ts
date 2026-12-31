import type { PreviewOptions } from './preview-options';

/**
 * An image a platform keeps prepared for previews.
 *
 * @remarks
 * The settings of a render carry neither image bytes nor a key.
 */
export interface PreviewSession {
  /** The visible layer over the prepared image, as PNG bytes. */
  render(options: PreviewOptions): Promise<Uint8Array>;
  /** Releases the prepared image. */
  dispose(): Promise<void>;
}
