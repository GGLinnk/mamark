import { engineFailure } from '../../engine/error/engine-failure';
import type { WorkerRequest, WorkerResponse } from './worker-protocol';

/** The functions of the WASM engine that answer requests. */
export interface EngineBindings {
  mark_png(image: Uint8Array, options: string, font: Uint8Array): Uint8Array;
  preview_png(image: Uint8Array, options: string, font: Uint8Array): Uint8Array;
  verify_mark(image: Uint8Array, label: string, key: string): string;
}

/** A response and the buffers that move with it. */
export interface Answer {
  response: WorkerResponse;
  transfer: Transferable[];
}

/** Runs a request and turns any failure into a response. */
export async function answerRequest(
  request: WorkerRequest, loadBindings: () => Promise<EngineBindings>,
): Promise<Answer> {
  try {
    const bindings = await loadBindings();
    if (request.action === 'verify') {
      const report: unknown = JSON.parse(bindings.verify_mark(
        new Uint8Array(request.image), request.identity.label, request.identity.key,
      ));
      return { response: { id: request.id, ok: true, answer: report }, transfer: [] };
    }
    const render = request.action === 'preview' ? bindings.preview_png : bindings.mark_png;
    const png = render(new Uint8Array(request.image), JSON.stringify(request.options), new Uint8Array(request.font));
    // The copy owns its buffer, so the transfer detaches nothing else.
    const transferred = new Uint8Array(png.byteLength);
    transferred.set(png);
    return { response: { id: request.id, ok: true, answer: transferred.buffer }, transfer: [transferred.buffer] };
  } catch (error) {
    const failure = engineFailure(error) ?? String(error);
    return { response: { id: request.id, ok: false, failure }, transfer: [] };
  }
}
