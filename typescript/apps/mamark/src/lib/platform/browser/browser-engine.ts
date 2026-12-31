import type { ExactPreviews } from '../../engine/engine';
import { engineError } from '../../engine/error/engine-error';
import { ProcessingInterruptedError } from '../../engine/error/processing-interrupted-error';
import { WorkerResponseError } from '../../engine/error/worker-response-error';
import type { Identity } from '../../engine/identity';
import type { MarkOptions } from '../../engine/mark-options';
import type { PreviewOptions } from '../../engine/preview-options';
import type { Verification } from '../../engine/verification';
import { verificationReport } from '../../engine/verification-report';
import { pngUrl } from './png-url';
import type { WorkerRequest, WorkerResponse } from './worker-protocol';

/** Time the browser is given to start reading a download before its URL is revoked. */
const DOWNLOAD_URL_LIFETIME_MS = 10_000;

type PendingRequest = {
  resolve(answer: unknown): void;
  reject(error: Error): void;
};

/** Sends each operation to a processing worker, started on first use. */
export class BrowserEngine implements ExactPreviews {
  readonly kind = 'web' as const;
  private worker: Worker | null = null;
  private nextId = 0;
  private pending = new Map<number, PendingRequest>();

  constructor(private readonly createWorker: () => Worker) {}

  private getWorker(): Worker {
    if (this.worker) return this.worker;
    const worker = this.createWorker();
    worker.onmessage = ({ data: response }: MessageEvent<WorkerResponse>) => {
      const request = this.pending.get(response.id);
      if (!request) return;
      this.pending.delete(response.id);
      if (response.ok) request.resolve(response.answer);
      else request.reject(engineError(response.failure));
    };
    worker.onerror = () => this.interrupt('worker-failed');
    worker.onmessageerror = () => this.interrupt('undecodable-message');
    this.worker = worker;
    return worker;
  }

  private request(message: WorkerRequest, transfers: Transferable[]): Promise<unknown> {
    return new Promise((resolve, reject) => {
      const worker = this.getWorker();
      this.pending.set(message.id, { resolve, reject });
      try { worker.postMessage(message, transfers); }
      catch (error) {
        this.pending.delete(message.id);
        reject(error);
      }
    });
  }

  private async render(
    action: 'preview' | 'mark', image: ArrayBuffer,
    options: PreviewOptions | MarkOptions, font: ArrayBuffer,
  ): Promise<Uint8Array> {
    const id = ++this.nextId;
    const message: WorkerRequest = action === 'preview'
      ? { id, action, image, options: { ...options } as PreviewOptions, font }
      : { id, action, image, options: { ...options } as MarkOptions, font };
    const rendered = await this.request(message, [image, font]);
    if (!(rendered instanceof ArrayBuffer)) throw new WorkerResponseError('render');
    return new Uint8Array(rendered);
  }

  preview(image: ArrayBuffer, options: PreviewOptions, font: ArrayBuffer): Promise<Uint8Array> {
    return this.render('preview', image, options, font);
  }

  mark(image: ArrayBuffer, options: MarkOptions, font: ArrayBuffer): Promise<Uint8Array> {
    return this.render('mark', image, options, font);
  }

  async verify(image: ArrayBuffer, identity: Identity): Promise<Verification> {
    const report = await this.request(
      { id: ++this.nextId, action: 'verify', image, identity: { ...identity } }, [image],
    );
    if (report instanceof ArrayBuffer) throw new WorkerResponseError('verification');
    return verificationReport(report);
  }

  async save(image: Uint8Array, name: string): Promise<'download-started'> {
    const url = pngUrl(image);
    const link = document.createElement('a');
    link.href = url;
    link.download = name;
    document.body.append(link);
    link.click();
    link.remove();
    setTimeout(() => URL.revokeObjectURL(url), DOWNLOAD_URL_LIFETIME_MS);
    return 'download-started';
  }

  dispose(): void {
    this.interrupt('requested');
  }

  private interrupt(reason: ProcessingInterruptedError['reason']): void {
    this.worker?.terminate();
    this.worker = null;
    for (const request of this.pending.values()) request.reject(new ProcessingInterruptedError(reason));
    this.pending.clear();
  }
}
