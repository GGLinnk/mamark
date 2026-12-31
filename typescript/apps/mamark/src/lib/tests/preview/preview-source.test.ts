import { expect, spyOn, test } from 'bun:test';
import { PreviewSource } from '../../preview/preview-source';
import type { PreviewOptions } from '../../engine/preview-options';
import type { PreviewSession } from '../../engine/preview-session';

const options = (): PreviewOptions => ({
  label: 'SYNTHETIC COPY', opacity: .42, density: 3, font_size: 32,
  crossed: true, max_edge: 1024,
});
const bytes = new Uint8Array([1, 2, 3]);

class CountedBlob extends Blob {
  reads = 0;
  override async arrayBuffer(): Promise<ArrayBuffer> {
    this.reads++;
    return super.arrayBuffer();
  }
}

test('100 settings updates transfer/read the source and font only once', async () => {
  const image = new CountedBlob([new Uint8Array(4 * 1024 * 1024)]);
  const font = new CountedBlob([bytes]);
  let preparations = 0, renders = 0, closes = 0;
  const source = new PreviewSource({
    preview: async () => { throw new Error('stateless fallback must not run'); },
    async preparePreview(input, face, maxEdge) {
      preparations++;
      expect(input.byteLength).toBe(image.size);
      expect(face.byteLength).toBe(font.size);
      expect(maxEdge).toBe(1024);
      return {
        async render(settings) { renders++; expect('key' in settings).toBe(false); return bytes; },
        async dispose() { closes++; },
      };
    },
  });
  for (let index = 0; index < 100; index++) {
    await source.render(image, font, { ...options(), opacity: .1 + index / 200 });
  }
  expect(preparations).toBe(1);
  expect(renders).toBe(100);
  expect(image.reads).toBe(1);
  expect(font.reads).toBe(1);
  source.dispose();
  await Promise.resolve();
  expect(closes).toBe(1);
});

test('source, font and resolution changes replace the session', async () => {
  let preparations = 0, closes = 0;
  const source = new PreviewSource({
    preview: async () => bytes,
    async preparePreview() {
      preparations++;
      return { render: async () => bytes, dispose: async () => { closes++; } };
    },
  });
  const a = new Blob([bytes]), b = new Blob([bytes]), font = new Blob([bytes]);
  await source.render(a, undefined, options());
  await source.render(b, undefined, options());
  await source.render(b, font, options());
  await source.render(b, font, { ...options(), max_edge: 512 });
  source.dispose();
  await Promise.resolve();
  expect(preparations).toBe(4);
  expect(closes).toBe(4);
});

test('late preparation after invalidation is released without rendering', async () => {
  const prepared = Promise.withResolvers<PreviewSession>();
  const started = Promise.withResolvers<void>();
  let closes = 0, renders = 0;
  const source = new PreviewSource({
    preview: async () => bytes,
    preparePreview: async () => { started.resolve(); return prepared.promise; },
  });
  const pending = source.render(new Blob([bytes]), undefined, options());
  const result = pending.then(() => 'unexpected success', error => String(error));
  await started.promise;
  source.clear();
  prepared.resolve({ render: async () => { renders++; return bytes; }, dispose: async () => { closes++; } });
  expect(await result).toContain('remplacée');
  await Promise.resolve();
  expect(closes).toBe(1);
  expect(renders).toBe(0);
});

test('settings are captured before asynchronous preparation', async () => {
  const prepared = Promise.withResolvers<PreviewSession>();
  let seen = 0;
  const source = new PreviewSource({ preview: async () => bytes, preparePreview: async () => prepared.promise });
  const settings = options();
  const result = source.render(new Blob([bytes]), undefined, settings);
  settings.opacity = .8;
  prepared.resolve({ render: async value => { seen = value.opacity; return bytes; }, dispose: async () => {} });
  await result;
  expect(seen).toBe(.42);
  source.dispose();
});

test('failed preparation is retryable and disposed sources cannot reopen', async () => {
  let calls = 0;
  const source = new PreviewSource({
    preview: async () => bytes,
    async preparePreview() {
      if (++calls === 1) throw new Error('synthetic failure');
      return { render: async () => bytes, dispose: async () => {} };
    },
  });
  const image = new Blob([bytes]);
  await expect(source.render(image, undefined, options())).rejects.toThrow('synthetic failure');
  expect(await source.render(image, undefined, options())).toBe(bytes);
  source.dispose();
  await expect(source.render(image, undefined, options())).rejects.toThrow('fermée');
  expect(calls).toBe(2);
});

test('a platform without prepared sessions renders each preview from the whole image', async () => {
  let calls = 0;
  const source = new PreviewSource({
    async preview(image, settings, font) {
      calls++;
      expect(new Uint8Array(image)).toEqual(bytes);
      expect(font.byteLength).toBe(0);
      expect(settings.label).toBe(options().label);
      return bytes;
    },
  });
  expect(await source.render(new Blob([bytes]), undefined, options())).toBe(bytes);
  expect(calls).toBe(1);
});

test('a preview that cannot be released is reported', async () => {
  const warnings = spyOn(console, 'warn').mockImplementation(() => {});
  const refusal = new Error('synthetic release failure');
  const source = new PreviewSource({
    preparePreview: async () => ({ render: async () => bytes, dispose: async () => { throw refusal; } }),
  });
  await source.render(new Blob([bytes]), undefined, options());
  source.dispose();
  await Bun.sleep(0);
  expect(warnings.mock.calls).toEqual([['Prepared preview not released', refusal]]);
  warnings.mockRestore();
});

test('a replaced preparation that fails is reported', async () => {
  const warnings = spyOn(console, 'warn').mockImplementation(() => {});
  const refusal = new Error('synthetic preparation failure');
  const prepared = Promise.withResolvers<PreviewSession>();
  const source = new PreviewSource({ preparePreview: () => prepared.promise });
  const pending = source.render(new Blob([bytes]), undefined, options()).catch(cause => cause);
  source.clear();
  prepared.reject(refusal);
  expect(await pending).toBe(refusal);
  await Bun.sleep(0);
  expect(warnings.mock.calls).toEqual([['Replaced preview was never prepared', refusal]]);
  warnings.mockRestore();
});
