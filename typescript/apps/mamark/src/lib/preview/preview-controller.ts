/** Delay that gathers the edits made together into one render. */
export const PREVIEW_INTERVAL_MS = 16;

/**
 * Runs one preview render at a time and keeps only the latest request waiting.
 *
 * @remarks
 * Continuous edits cannot starve rendering.
 * A result is published only for the document it was requested for.
 */
export class PreviewController<T> {
  private revision = 0;
  private epoch = 0;
  private timer: ReturnType<typeof setTimeout> | undefined;
  private pending: { revision: number; epoch: number; render: () => Promise<T> } | undefined;
  private running: Promise<void> | undefined;
  private disposed = false;

  constructor(
    private readonly publish: (frame: T, current: boolean) => void,
    private readonly reportFailure: (cause: unknown) => void,
    private readonly interval = PREVIEW_INTERVAL_MS,
    private readonly publishIntermediate = false,
  ) {}

  /** Asks for a render, which replaces the one still waiting. */
  request(render: () => Promise<T>): void {
    if (this.disposed) return;
    this.pending = { revision: ++this.revision, epoch: this.epoch, render };
    // A running timer is left alone, so that a render starts while the settings keep changing.
    if (!this.running && this.timer === undefined) {
      this.timer = setTimeout(() => {
        this.timer = undefined;
        this.drain();
      }, this.interval);
    }
  }

  private drain(): void {
    if (this.running || !this.pending || this.disposed) return;
    const next = this.pending;
    this.pending = undefined;
    this.running = Promise.resolve().then(next.render).then(frame => {
      const current = next.revision === this.revision;
      if (!this.disposed && next.epoch === this.epoch && (current || this.publishIntermediate)) {
        // An intermediate frame is published as not current, and cancel() drops it too.
        this.publish(frame, current);
      }
    }).catch(error => {
      if (!this.disposed && next.epoch === this.epoch && next.revision === this.revision) {
        this.reportFailure(error);
      }
    }).finally(() => {
      this.running = undefined;
      this.drain();
    });
  }

  /** Drops the waiting render and everything the running one would publish. */
  cancel(): void {
    ++this.epoch;
    ++this.revision;
    clearTimeout(this.timer);
    this.timer = undefined;
    this.pending = undefined;
  }

  /**
   * Waits for the running render and the waiting one.
   *
   * @remarks
   * Cancel first to wait for the running render only.
   */
  async idle(): Promise<void> {
    if (this.timer !== undefined) {
      clearTimeout(this.timer);
      this.timer = undefined;
      this.drain();
    }
    while (this.running) await this.running;
  }

  /** Cancels, and refuses any later request. */
  dispose(): void {
    this.cancel();
    this.disposed = true;
  }
}
