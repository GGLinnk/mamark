import type { PreparedPreviews, PreviewEngine } from '../engine/engine';
import { PreviewSourceError } from '../engine/error/preview-source-error';
import type { PreviewOptions } from '../engine/preview-options';
import type { PreviewSession } from '../engine/preview-session';
import { readFile } from '../files/read-file';

type PreparedSource = {
  image: Blob;
  font: Blob | undefined;
  maxEdge: number;
  session: Promise<PreviewSession>;
};

/**
 * Owns the prepared image of the previews.
 *
 * @remarks
 * Replacing or disposing releases a preparation that completes afterwards too.
 */
export class PreviewSource {
  private prepared: PreparedSource | undefined;
  private disposed = false;

  constructor(private readonly engine: PreviewEngine) {}

  /**
   * The preview of an image with these settings, preparing the image when it changes.
   *
   * @remarks
   * Rejects when the source is closed, or when another image replaces this one meanwhile.
   */
  async render(image: Blob, font: Blob | undefined, options: PreviewOptions): Promise<Uint8Array> {
    if (this.disposed) throw new PreviewSourceError('disposed');
    // Settings are copied before the first wait, so that later edits do not reach this render.
    const settings = structuredClone(options);
    if (!('preparePreview' in this.engine)) {
      return this.engine.preview(await readFile(image, 'image'), settings,
        font ? await readFile(font, 'font') : new ArrayBuffer(0));
    }
    const current = this.prepared;
    if (!current || current.image !== image || current.font !== font || current.maxEdge !== settings.max_edge) {
      this.clear();
      const replacement: PreparedSource = {
        image, font, maxEdge: settings.max_edge,
        session: this.prepare(this.engine, image, font, settings.max_edge),
      };
      this.prepared = replacement;
      // A failed preparation is forgotten, so that the next request tries again.
      void replacement.session.catch(() => { if (this.prepared === replacement) this.prepared = undefined; });
    }
    const prepared = this.prepared!;
    const session = await prepared.session;
    if (this.disposed || this.prepared !== prepared) throw new PreviewSourceError('replaced');
    return session.render(settings);
  }

  private async prepare(
    engine: PreparedPreviews, image: Blob, font: Blob | undefined, maxEdge: number,
  ): Promise<PreviewSession> {
    const imageBytes = await readFile(image, 'image');
    const fontBytes = font ? await readFile(font, 'font') : new ArrayBuffer(0);
    return engine.preparePreview(imageBytes, fontBytes, maxEdge);
  }

  /** Releases the prepared image. */
  clear(): void {
    const replaced = this.prepared;
    this.prepared = undefined;
    // Each session closes by its own identifier, never the one that replaces it.
    if (!replaced) return;
    void replaced.session.then(
      session => session.dispose().catch(cause => console.warn('Prepared preview not released', cause)),
      cause => console.warn('Replaced preview was never prepared', cause),
    );
  }

  /** Releases the prepared image, and refuses any later render. */
  dispose(): void {
    this.disposed = true;
    this.clear();
  }
}
