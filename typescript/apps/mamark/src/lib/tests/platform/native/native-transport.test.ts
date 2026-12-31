import { expect, test } from 'bun:test';
import { describeFailure } from '../../../engine/error/describe-failure';
import type { ImageResponseError } from '../../../engine/error/image-response-error';
import { VerificationReportError } from '../../../engine/error/verification-report-error';
import { createNativeEngine } from '../../../platform/native/native-engine';
import { imageResponse } from '../../../platform/native/image-response';
import { encodeRequest, NativeTransport, type Invoke } from '../../../platform/native/native-transport';
import type { MarkOptions } from '../../../engine/mark-options';
import type { PreviewOptions } from '../../../engine/preview-options';

const png = Uint8Array.from([137, 80, 78, 71, 13, 10, 26, 10]);
const visible: PreviewOptions = {
  label: 'COPIE ÉTÉ', opacity: 0.42, density: 3, font_size: 32, crossed: true, max_edge: 1600,
};
const marked: MarkOptions = {
  label: visible.label, opacity: visible.opacity, density: visible.density, font_size: visible.font_size,
  crossed: visible.crossed, key: 'synthetic-test-secret-0123456789', invisible: true,
};

function decodeArgument(args: unknown): Uint8Array {
  const wire = args as { version: number; encoding: string; data: string };
  expect(wire.version).toBe(1);
  expect(wire.encoding).toBe('base64');
  expect(typeof wire.data).toBe('string');
  return Uint8Array.from(atob(wire.data), char => char.charCodeAt(0));
}

test('Base64 preserves byte boundaries, subarray offsets, padding and large inputs', () => {
  for (const length of [0, 1, 2, 3, 255, 24 * 1024 - 1, 24 * 1024, 24 * 1024 + 1, 1024 * 1024 + 2]) {
    const storage = Uint8Array.from({ length: length + 7 }, (_, index) => index & 255);
    const bytes = storage.subarray(3, length + 3);
    expect(decodeArgument(encodeRequest(bytes, 'base64'))).toEqual(bytes);
  }
});

test('all native operations use negotiated Android JSON transport, once per operation', async () => {
  const calls: string[] = [];
  const invoke: Invoke = async <T>(command: string, args?: unknown, sent?: unknown): Promise<T> => {
    calls.push(command);
    if (command === 'native_transport') return { version: 1, requestEncoding: 'base64' } as T;
    if (command === 'render_preview_native') {
      const { id, options } = args as { id: number; options: PreviewOptions };
      expect(id).toBe(7);
      expect(options).toEqual(visible);
      return Array.from(png) as T;
    }
    const bytes = decodeArgument(args);
    if (command === 'save_png') {
      expect(bytes).toEqual(png);
      expect(sent).toEqual({ headers: { 'mamark-file-name': 'mamark-pi%C3%A8ce.png' } });
      return true as T;
    }
    expect(new TextDecoder().decode(bytes.subarray(0, 4))).toBe('MAM1');
    const jsonLength = new DataView(bytes.buffer).getUint32(4, true);
    const options = JSON.parse(new TextDecoder().decode(bytes.subarray(12, 12 + jsonLength)));
    if (command === 'prepare_preview_native') {
      expect(options).toEqual({ max_edge: visible.max_edge });
      return 7 as T;
    }
    expect(options.label).toBe(visible.label);
    if (command === 'verify_mark_native') {
      return { detected: true, matching_bits: 128, total_bits: 128, matching_carriers: 1, carriers: 4 } as T;
    }
    return Array.from(png) as T;
  };
  const engine = createNativeEngine(invoke);
  const input = png.slice().buffer;
  if (!('preparePreview' in engine)) throw new Error('the native engine keeps the image prepared');
  const session = await engine.preparePreview(input, new ArrayBuffer(0), visible.max_edge);
  expect(await session.render(visible)).toEqual(png);
  expect(await engine.mark(input, marked, new ArrayBuffer(0))).toEqual(png);
  expect((await engine.verify(input, { label: visible.label, key: marked.key })).detected).toBe(true);
  expect(await engine.save(png, 'mamark-pièce.png')).toBe('saved');
  expect(new Uint8Array(input)).toEqual(png);
  expect(calls).toEqual([
    'native_transport', 'prepare_preview_native', 'render_preview_native',
    'mark_png_native', 'verify_mark_native', 'save_png',
  ]);
});

test('desktop requests remain raw without a Base64 roundtrip', async () => {
  const payload = new Uint8Array([0, 1, 2, 255]).subarray(1, 3);
  const invoke: Invoke = async <T>(command: string, args?: unknown): Promise<T> => {
    if (command === 'native_transport') return { version: 1, requestEncoding: 'raw' } as T;
    expect(args).toBe(payload);
    return 42 as T;
  };
  expect(await new NativeTransport(invoke).send('test', payload)).toBe(42);
  expect(encodeRequest(payload, 'raw')).toBe(payload);
});

test('concurrent operations share capability negotiation and a failed save is never retried', async () => {
  const calls: string[] = [];
  const invoke: Invoke = async <T>(command: string): Promise<T> => {
    calls.push(command);
    if (command === 'native_transport') {
      await Bun.sleep(1);
      return { version: 1, requestEncoding: 'base64' } as T;
    }
    throw new Error('synthetic provider failure');
  };
  const engine = createNativeEngine(invoke);
  const results = await Promise.allSettled([engine.save(png, 'first.png'), engine.save(png, 'second.png')]);
  expect(results.every(result => result.status === 'rejected')).toBe(true);
  expect(calls).toEqual(['native_transport', 'save_png', 'save_png']);
});

test('invalid capabilities and oversized messages fail before an image is sent', async () => {
  for (const value of [null, {}, { version: 2, requestEncoding: 'base64' }, { version: 1, requestEncoding: 'guess' }]) {
    const calls: string[] = [];
    const invoke: Invoke = async <T>(command: string): Promise<T> => { calls.push(command); return value as T; };
    await expect(new NativeTransport(invoke).send('save_png', png)).rejects.toThrow();
    expect(calls).toEqual(['native_transport']);
  }
  const invoke: Invoke = async () => { throw new Error('IPC must not be called'); };
  await expect(new NativeTransport(invoke).send('save_png', png, 1)).rejects.toThrow('limites');
  expect(() => encodeRequest(png, 'base64', 1)).toThrow('limites');
});

test('only valid PNG byte responses are accepted without numeric coercion', () => {
  for (const value of [png, png.slice().buffer, Array.from(png)]) expect(imageResponse(value)).toEqual(png);
  for (const value of [null, {}, 'png', [256], [-1], [1.5], [NaN], ['137'], new Array(8), png.subarray(0, 7)]) {
    expect(() => imageResponse(value)).toThrow();
  }
});

test('each refused capability and response names its own cause', async () => {
  const capability = (value: unknown) => new NativeTransport(async <T>() => value as T).send('test', png);
  await expect(capability(null)).rejects.toMatchObject({ reason: 'not-an-object' });
  await expect(capability({ version: 2, requestEncoding: 'base64' })).rejects.toMatchObject({ reason: 'version' });
  await expect(capability({ version: 1, requestEncoding: 'guess' })).rejects.toMatchObject({ reason: 'encoding' });
  const reason = (value: unknown): unknown => {
    try { imageResponse(value); } catch (cause) { return (cause as ImageResponseError).reason; }
    return undefined;
  };
  expect(reason('png')).toBe('not-bytes');
  expect(reason([256])).toBe('byte-out-of-range');
  expect(reason(new Uint8Array(8))).toBe('not-png');
});

test('a command refused by the application is shown in French by its cause', async () => {
  const refusal = { code: 709, name: 'PreviewSessionExpired', message: 'Preview session expired' };
  const invoke: Invoke = async <T>(command: string): Promise<T> => {
    if (command === 'native_transport') return { version: 1, requestEncoding: 'raw' } as T;
    throw command === 'verify_mark_native' ? 'command verify_mark_native not found' : refusal;
  };
  const engine = createNativeEngine(invoke);
  const exported = await engine.mark(png.slice().buffer, marked, new ArrayBuffer(0)).catch(cause => cause);
  expect(describeFailure(exported)).toBe('La session d’aperçu a expiré.');
  const unnumbered = await engine.verify(png.slice().buffer, { label: 'A', key: marked.key }).catch(cause => cause);
  expect(describeFailure(unnumbered)).toContain('command verify_mark_native not found');
});

test('a native verification answer that is not a whole report is refused', async () => {
  const engine = createNativeEngine(async <T>(command: string) =>
    (command === 'native_transport' ? { version: 1, requestEncoding: 'raw' } : { matching_bits: 3 }) as T);
  await expect(engine.verify(png.slice().buffer, { label: visible.label, key: marked.key }))
    .rejects.toBeInstanceOf(VerificationReportError);
});
