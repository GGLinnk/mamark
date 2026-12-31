import { expect, test } from 'bun:test';
import { describeFailure } from '../../../engine/error/describe-failure';
import { EngineRefusalError } from '../../../engine/error/engine-refusal-error';
import { ProcessingInterruptedError } from '../../../engine/error/processing-interrupted-error';
import { VerificationReportError } from '../../../engine/error/verification-report-error';
import { WorkerResponseError } from '../../../engine/error/worker-response-error';
import { BrowserEngine } from '../../../platform/browser/browser-engine';
import type { WorkerRequest, WorkerResponse } from '../../../platform/browser/worker-protocol';
import { french } from '../../../text/french';

/** Stands for the processing worker: records requests and answers when told to. */
class FakeWorker {
  onmessage: ((event: MessageEvent<WorkerResponse>) => void) | null = null;
  onerror: (() => void) | null = null;
  onmessageerror: (() => void) | null = null;
  readonly requests: WorkerRequest[] = [];
  terminated = false;

  postMessage(message: WorkerRequest): void {
    this.requests.push(message);
  }

  answer(response: WorkerResponse): void {
    this.onmessage?.({ data: response } as MessageEvent<WorkerResponse>);
  }

  terminate(): void {
    this.terminated = true;
  }
}

function harness() {
  const workers: FakeWorker[] = [];
  const engine = new BrowserEngine(() => {
    const worker = new FakeWorker();
    workers.push(worker);
    return worker as unknown as Worker;
  });
  return { engine, workers };
}

const identity = { label: 'SYNTHETIC COPY', key: 'synthetic-secret-0123456789abcdef' };
const report = { detected: true, matching_bits: 128, total_bits: 128, matching_carriers: 1, carriers: 4 };

test('each answer settles the request that carries its identifier', async () => {
  const { engine, workers } = harness();
  const first = engine.verify(new ArrayBuffer(1), identity);
  const second = engine.verify(new ArrayBuffer(1), identity);
  const [worker] = workers;
  expect(workers).toHaveLength(1);
  const [firstRequest, secondRequest] = worker!.requests;
  worker!.answer({ id: secondRequest!.id, ok: true, answer: { ...report, detected: false } });
  worker!.answer({ id: firstRequest!.id, ok: true, answer: report });
  expect((await first).detected).toBe(true);
  expect((await second).detected).toBe(false);
});

test('a refusal of the worker is shown in French by its cause', async () => {
  const { engine, workers } = harness();
  const pending = engine.verify(new ArrayBuffer(1), identity);
  const failure = { code: 303, name: 'UnsupportedFormat', message: 'unsupported format' };
  workers[0]!.answer({ id: workers[0]!.requests[0]!.id, ok: false, failure });
  const rejection = await pending.catch(cause => cause);
  expect(rejection).toBeInstanceOf(EngineRefusalError);
  expect(describeFailure(rejection)).toBe('Formats pris en charge : PNG, JPEG et WebP.');
});

test('a result of another operation is refused', async () => {
  const { engine, workers } = harness();
  const pending = engine.verify(new ArrayBuffer(1), identity);
  workers[0]!.answer({ id: workers[0]!.requests[0]!.id, ok: true, answer: new ArrayBuffer(1) });
  await expect(pending).rejects.toThrow(WorkerResponseError);
});

test('a crash, an unreadable answer and a stop are told apart, and a new worker takes over', async () => {
  const causes = [
    ['worker-failed', (worker: FakeWorker) => worker.onerror?.()],
    ['undecodable-message', (worker: FakeWorker) => worker.onmessageerror?.()],
  ] as const;
  const { engine, workers } = harness();
  const texts = new Set<string>();
  for (const [reason, interrupt] of causes) {
    const pending = engine.verify(new ArrayBuffer(1), identity).catch(cause => cause);
    const worker = workers.at(-1)!;
    interrupt(worker);
    const failure = await pending;
    expect(failure).toBeInstanceOf(ProcessingInterruptedError);
    expect(failure.reason).toBe(reason);
    expect(worker.terminated).toBe(true);
    texts.add(describeFailure(failure));
  }
  const pending = engine.verify(new ArrayBuffer(1), identity).catch(cause => cause);
  engine.dispose();
  const failure = await pending;
  expect(failure.reason).toBe('requested');
  texts.add(describeFailure(failure));
  expect(texts.size).toBe(3);
  expect(workers).toHaveLength(3);
});

test('a verification answer that is not a whole report is refused under its own text', async () => {
  const { engine, workers } = harness();
  const { detected, ...partial } = report;
  for (const answer of [partial, { ...report, detected: 'yes' }, { ...report, carriers: Number.NaN }, null]) {
    const pending = engine.verify(new ArrayBuffer(1), identity).catch(cause => cause);
    const worker = workers[0]!;
    worker.answer({ id: worker.requests.at(-1)!.id, ok: true, answer });
    const failure = await pending;
    expect(failure).toBeInstanceOf(VerificationReportError);
    expect(describeFailure(failure)).toBe(french.failures.incompleteReport);
  }
});
