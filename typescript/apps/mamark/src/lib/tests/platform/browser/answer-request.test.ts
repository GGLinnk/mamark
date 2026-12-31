import { expect, test } from 'bun:test';
import type { PreviewOptions } from '../../../engine/preview-options';
import { answerRequest, type EngineBindings } from '../../../platform/browser/answer-request';

const options: PreviewOptions = {
  label: 'SYNTHETIC COPY', opacity: .42, density: 3, font_size: 32, crossed: true, max_edge: 1600,
};
const unused = (): never => { throw new Error('another operation was called'); };
const bindings = (overrides: Partial<EngineBindings>) => async (): Promise<EngineBindings> =>
  ({ mark_png: unused, preview_png: unused, verify_mark: unused, ...overrides });

test('a render sends the settings as JSON and moves a buffer of its own', async () => {
  const memory = new Uint8Array([9, 9, 1, 2, 3, 9]);
  let received = '';
  const { response, transfer } = await answerRequest(
    { id: 4, action: 'preview', image: new ArrayBuffer(2), options, font: new ArrayBuffer(0) },
    bindings({ preview_png: (_image, json) => { received = json; return memory.subarray(2, 5); } }),
  );
  expect(JSON.parse(received)).toEqual(options);
  if (!response.ok || !(response.answer instanceof ArrayBuffer)) throw new Error('a rendered image was expected');
  expect(response.id).toBe(4);
  expect(new Uint8Array(response.answer)).toEqual(new Uint8Array([1, 2, 3]));
  expect(transfer).toEqual([response.answer]);
  expect(response.answer).not.toBe(memory.buffer);
});

test('a verification answers with the report of the engine', async () => {
  const report = { detected: false, matching_bits: 60, total_bits: 128, matching_carriers: .4, carriers: 10 };
  const { response } = await answerRequest(
    { id: 5, action: 'verify', image: new ArrayBuffer(1), identity: { label: 'A', key: 'B' } },
    bindings({
      verify_mark: (_image, label, key) => JSON.stringify({ ...report, detected: label === 'A' && key === 'B' }),
    }),
  );
  expect(response).toEqual({ id: 5, ok: true, answer: { ...report, detected: true } });
});

test('a refusal and a failed start are both answered under the request identifier', async () => {
  const request = {
    id: 6, action: 'mark', image: new ArrayBuffer(1), font: new ArrayBuffer(0),
    options: { ...options, key: '', invisible: false },
  } as const;
  const thrown = { code: 303, name: 'UnsupportedFormat', message: 'unsupported format' };
  const refused = await answerRequest(request, bindings({ mark_png: () => { throw thrown; } }));
  expect(refused.response).toEqual({ id: 6, ok: false, failure: thrown });
  const unstarted = await answerRequest(request, async () => { throw new TypeError('no module'); });
  expect(unstarted.response).toEqual({ id: 6, ok: false, failure: 'TypeError: no module' });
});
