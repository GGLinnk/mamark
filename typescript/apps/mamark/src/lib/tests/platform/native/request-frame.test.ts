import { expect, test } from 'bun:test';
import { describeFailure } from '../../../engine/error/describe-failure';
import { RequestTooLargeError } from '../../../engine/error/request-too-large-error';
import { MAX_FONT_BYTES, MAX_INPUT_BYTES, MAX_OPTIONS_BYTES } from '../../../options/limits';
import { requestFrame } from '../../../platform/native/request-frame';

test('a request frame round-trips UTF-8 options and raw bytes', () => {
  const identity = { label: 'COPIE / ÉTÉ', key: 'synthetic-secret-0123456789abcdef' };
  const image = new Uint8Array([137, 80, 78, 71]).buffer;
  const font = new Uint8Array([1, 2, 3]).buffer;
  const result = requestFrame(image, identity, font);
  const header = new DataView(result);
  expect(Array.from(new Uint8Array(result, 0, 4))).toEqual([77, 65, 77, 49]);
  const length = header.getUint32(4, true);
  expect(header.getUint32(8, true)).toBe(3);
  expect(JSON.parse(new TextDecoder().decode(new Uint8Array(result, 12, length)))).toEqual(identity);
  expect(Array.from(new Uint8Array(result, 12 + length))).toEqual([1, 2, 3, 137, 80, 78, 71]);
  expect(Array.from(new Uint8Array(image))).toEqual([137, 80, 78, 71]);
});

test('each oversized part is refused under its own name', () => {
  const image = new ArrayBuffer(1);
  const identity = { label: 'x'.repeat(MAX_OPTIONS_BYTES), key: '' };
  const refusal = (call: () => unknown): unknown => {
    try { call(); } catch (cause) { return cause; }
    return undefined;
  };
  const cases = [
    ['image', refusal(() => requestFrame(new ArrayBuffer(MAX_INPUT_BYTES + 1), { max_edge: 1 }))],
    ['font', refusal(() => requestFrame(image, { max_edge: 1 }, new ArrayBuffer(MAX_FONT_BYTES + 1)))],
    ['settings', refusal(() => requestFrame(image, identity))],
  ] as const;
  for (const [part, cause] of cases) {
    expect(cause).toBeInstanceOf(RequestTooLargeError);
    expect((cause as RequestTooLargeError).part).toBe(part);
  }
  expect(new Set(cases.map(([, cause]) => describeFailure(cause))).size).toBe(cases.length);
});
