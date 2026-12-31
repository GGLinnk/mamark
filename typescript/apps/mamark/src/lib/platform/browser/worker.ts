// Decoding, visible rendering and the DCT run in this worker, off the interface thread.
import init, { mark_png, preview_png, verify_mark } from '../../wasm/pkg/mamark_wasm.js';
import { startOnce } from '../start-once';
import { answerRequest, type EngineBindings } from './answer-request';
import type { WorkerRequest, WorkerResponse } from './worker-protocol';

const scope = self as unknown as {
  onmessage: ((event: MessageEvent<WorkerRequest>) => void) | null;
  postMessage(message: WorkerResponse, transfer?: Transferable[]): void;
};
const loadBindings = startOnce(async (): Promise<EngineBindings> => {
  await init();
  return { mark_png, preview_png, verify_mark };
});

scope.onmessage = async ({ data: request }) => {
  const { response, transfer } = await answerRequest(request, loadBindings);
  scope.postMessage(response, transfer);
};
