import { untrack } from 'svelte';
import type { Engine } from '../engine/engine';
import { describeFailure } from '../engine/error/describe-failure';
import type { PreviewOptions } from '../engine/preview-options';
import type { Verification } from '../engine/verification';
import { readFile } from '../files/read-file';
import { defaultOptions, freshSeed } from '../options/default-options';
import { exportName } from '../options/export-name';
import { blankLabel, validIdentity } from '../options/identity-validation';
import { ACCEPTED_IMAGE_TYPES, MAX_FONT_BYTES, MAX_INPUT_BYTES } from '../options/limits';
import { pngUrl } from '../platform/browser/png-url';
import { PREVIEW_INTERVAL_MS, PreviewController } from '../preview/preview-controller';
import { PreviewSource } from '../preview/preview-source';
import { french } from '../text/french';

const PREPARED_PREVIEW_MAXIMUM_EDGE = 1024;
const EXACT_PREVIEW_MAXIMUM_EDGE = 1600;

/** Whether the session protects an image or verifies one. */
export type Mode = 'mark' | 'verify';

/** The document being worked on: its inputs, its preview, its results and their object URLs. */
export class DocumentSession {
  mode = $state<Mode>('mark');
  options = $state(defaultOptions());
  source = $state.raw<File>();
  font = $state.raw<File>();
  originalUrl = $state('');
  previewUrl = $state('');
  outputUrl = $state('');
  outcome = $state.raw<Verification>();
  busy = $state(false);
  previewLoading = $state(false);
  previewError = $state('');
  error = $state('');
  status = $state('');
  readonly canProcess = $derived(!!this.source && !this.busy && validIdentity(this.options, this.mode === 'verify'));
  readonly textMissing = $derived(blankLabel(this.options.label));

  private readonly engine: Engine;
  private readonly previewSource: PreviewSource;
  private readonly previews: PreviewController<Uint8Array>;
  private output: Uint8Array | undefined;
  private lastSource: File | undefined;
  private lastFont: File | undefined;
  private lastPreview = '';

  /** The settings that shape the visible layer, without the key or the invisible mark. */
  private readonly visible: PreviewOptions = $derived.by(() => ({
    label: this.options.label, opacity: this.options.opacity, density: this.options.density,
    font_size: this.options.font_size, crossed: this.options.crossed,
    max_edge: 'preparePreview' in this.engine ? PREPARED_PREVIEW_MAXIMUM_EDGE : EXACT_PREVIEW_MAXIMUM_EDGE,
    appearance: this.options.appearance,
  }));

  constructor(engine: Engine) {
    this.engine = engine;
    this.previewSource = new PreviewSource(engine);
    this.previews = new PreviewController<Uint8Array>((bytes, current) => {
      if (this.previewUrl) URL.revokeObjectURL(this.previewUrl);
      this.previewUrl = pngUrl(bytes);
      this.previewLoading = !current;
      this.previewError = '';
    }, cause => {
      this.previewLoading = false;
      this.previewError = describeFailure(cause);
      this.lastPreview = '';
    }, PREVIEW_INTERVAL_MS, true);
  }

  /**
   * Keeps the preview and the results in step with the inputs.
   *
   * @remarks
   * Called while a component initialises, which then owns the two effects.
   * Both run before the page is updated, the preview first, so no stale result is painted.
   */
  follow(): void {
    $effect.pre(() => {
      const { source, font, mode, busy } = this;
      const settings = $state.snapshot(this.visible);
      untrack(() => this.updatePreview(source, font, settings, mode, busy));
    });
    $effect.pre(() => {
      // Read for the effect to run again when any of them changes.
      void [this.source, this.font, this.mode, JSON.stringify(this.options)];
      untrack(() => this.invalidateOutput());
    });
  }

  /** Takes a new image, or keeps the current one and says why the file is refused. */
  selectSource(file: File | undefined): void {
    if (!file || this.busy) return;
    if (file.size > MAX_INPUT_BYTES) {
      this.error = french.files.imageTooLarge;
      return;
    }
    if (file.type && !(ACCEPTED_IMAGE_TYPES as readonly string[]).includes(file.type)) {
      this.error = french.files.unsupportedImage;
      return;
    }
    this.previews.cancel();
    this.previewSource.clear();
    for (const url of [this.originalUrl, this.previewUrl]) if (url) URL.revokeObjectURL(url);
    this.previewUrl = '';
    this.originalUrl = URL.createObjectURL(file);
    this.source = file;
    if (this.options.appearance) this.options.appearance = { ...this.options.appearance, seed: freshSeed() };
    this.error = '';
  }

  /** Takes a local font, or the built-in one when there is none, and says whether it was taken. */
  selectFont(file: File | undefined): boolean {
    if (file && file.size > MAX_FONT_BYTES) {
      this.error = french.files.fontTooLarge;
      return false;
    }
    this.previews.cancel();
    this.previewSource.clear();
    this.font = file;
    this.error = '';
    return true;
  }

  /** Marks or verifies the current image with the settings as they are now. */
  async process(): Promise<void> {
    if (!this.source || !this.canProcess) return;
    const image = this.source;
    const settings = $state.snapshot(this.options);
    const font = this.font;
    this.busy = true;
    this.error = '';
    this.status = '';
    this.previews.cancel();
    try {
      await this.previews.idle();
      const bytes = await readFile(image, 'image');
      if (this.mode === 'verify') {
        this.outcome = await this.engine.verify(bytes, { label: settings.label, key: settings.key });
        this.status = this.outcome.detected ? french.status.detected : french.status.notDetected;
      } else {
        this.output = await this.engine.mark(bytes, settings, font ? await readFile(font, 'font') : new ArrayBuffer(0));
        if (this.outputUrl) URL.revokeObjectURL(this.outputUrl);
        this.outputUrl = pngUrl(this.output);
        this.status = french.status.exportReady;
      }
    } catch (cause) {
      this.error = describeFailure(cause);
    } finally {
      this.busy = false;
    }
  }

  /** Saves the export under a name built from the source name. */
  async save(): Promise<void> {
    if (!this.output || !this.source) return;
    // Emptied first, so that the same result twice is still a change to announce.
    this.error = '';
    this.status = '';
    try {
      const saved = await this.engine.save(this.output, exportName(this.source.name));
      this.status = saved === 'saved' ? french.status.saved
        : saved === 'cancelled' ? french.status.saveCancelled : french.status.downloadStarted;
    } catch (cause) {
      this.error = describeFailure(cause);
    }
  }

  /** Stops the work in progress and releases the object URLs. */
  dispose(): void {
    this.previews.dispose();
    this.previewSource.dispose();
    this.engine.dispose();
    for (const url of [this.originalUrl, this.previewUrl, this.outputUrl]) if (url) URL.revokeObjectURL(url);
  }

  private invalidateOutput(): void {
    if (this.outputUrl) URL.revokeObjectURL(this.outputUrl);
    this.outputUrl = '';
    this.output = undefined;
    this.outcome = undefined;
    this.status = '';
  }

  private updatePreview(
    image: File | undefined, font: File | undefined, settings: PreviewOptions, mode: Mode, processing: boolean,
  ): void {
    if (processing) {
      if (this.previewLoading) this.lastPreview = '';
      this.previews.cancel();
      this.previewLoading = false;
      return;
    }
    if (!image || mode !== 'mark' || blankLabel(settings.label)) {
      this.previews.cancel();
      this.previewLoading = false;
      // Nothing is asked for here, so no refusal of an earlier request stands.
      this.previewError = '';
      this.lastPreview = '';
      this.previewSource.clear();
      if (this.previewUrl) URL.revokeObjectURL(this.previewUrl);
      this.previewUrl = '';
      return;
    }
    const signature = JSON.stringify(settings);
    if (image === this.lastSource && font === this.lastFont && signature === this.lastPreview) return;
    this.lastSource = image;
    this.lastFont = font;
    this.lastPreview = signature;
    this.previewLoading = true;
    this.previewError = '';
    this.previews.request(() => this.previewSource.render(image, font, settings));
  }
}
