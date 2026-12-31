import { afterEach, expect, spyOn, test } from 'bun:test';
import { flushSync } from 'svelte';
import type { Engine } from '../../engine/engine';
import { EngineRefusalError } from '../../engine/error/engine-refusal-error';
import type { MarkOptions } from '../../engine/mark-options';
import type { PreviewOptions } from '../../engine/preview-options';
import { MAX_LABEL_CHARACTERS } from '../../options/limits';
import { DocumentSession } from '../../state/document-session.svelte';
import { french } from '../../text/french';
import { effectRoot } from '../support/effect-root.svelte';

const png = new Uint8Array([137, 80, 78, 71, 13, 10, 26, 10]);
const report = { detected: true, matching_bits: 128, total_bits: 128, matching_carriers: 1, carriers: 4 };
const image = () => new File([png], 'document.png', { type: 'image/png' });
const tooLong = { code: 202, name: 'LabelTooLong', message: 'the label is too long' };
/** A file that was moved or changed after it was chosen. */
class GoneFile extends File {
  override async arrayBuffer(): Promise<ArrayBuffer> {
    throw new DOMException('The requested file could not be read', 'NotReadableError');
  }
}
const cleanups: (() => void)[] = [];
afterEach(() => { for (const cleanup of cleanups.splice(0)) cleanup(); });

/** A session over an engine that records what it receives. */
function harness() {
  const previews: PreviewOptions[] = [];
  const marks: MarkOptions[] = [];
  let disposed = false;
  const engine: Engine = {
    kind: 'web',
    async preview(_image, options) {
      if (options.label.length > MAX_LABEL_CHARACTERS) throw new EngineRefusalError(tooLong);
      previews.push(options);
      return png;
    },
    async mark(_image, options) { marks.push(options); return png; },
    async verify() { return report; },
    async save() { return 'saved'; },
    dispose() { disposed = true; },
  };
  const session = new DocumentSession(engine);
  const stop = effectRoot(() => session.follow());
  cleanups.push(stop);
  flushSync();
  return { session, engine, previews, marks, isDisposed: () => disposed };
}

/** Lets the coalescing timer and the pending render run. */
const settle = () => Bun.sleep(40);

async function withImage() {
  const context = harness();
  context.session.selectSource(image());
  flushSync();
  await settle();
  return context;
}

test('choosing an image renders one preview from plain settings', async () => {
  const { session, previews } = await withImage();
  expect(previews).toHaveLength(1);
  expect(session.previewUrl).toStartWith('blob:');
  expect(session.previewLoading).toBe(false);
  expect(() => structuredClone(previews[0])).not.toThrow();
  expect('key' in previews[0]!).toBe(false);
});

test('only the settings of the visible layer render a new preview, nested ones included', async () => {
  const { session, previews } = await withImage();
  session.options.key = 'another-synthetic-secret-0123456789';
  session.options.invisible = false;
  flushSync();
  await settle();
  expect(previews).toHaveLength(1);
  session.options.opacity = 0.6;
  flushSync();
  await settle();
  session.options.appearance!.wave = 0.5;
  flushSync();
  await settle();
  expect(previews.map(options => [options.opacity, options.appearance!.wave])).toEqual([
    [0.42, 0.035], [0.6, 0.035], [0.6, 0.5],
  ]);
});

test('a change of input drops the preview first, then the results, before anything else runs', async () => {
  const { session } = await withImage();
  await session.process();
  flushSync();
  await settle();
  const { previewUrl, outputUrl } = session;
  expect([previewUrl, outputUrl].every(url => url.startsWith('blob:'))).toBe(true);
  const revoked = spyOn(URL, 'revokeObjectURL');
  session.options.label = '   ';
  flushSync();
  expect(revoked.mock.calls).toEqual([[previewUrl], [outputUrl]]);
  expect([session.previewUrl, session.outputUrl, session.status]).toEqual(['', '', '']);
  revoked.mockRestore();
});

test('marking uses the settings of that moment and announces the export', async () => {
  const { session, marks } = await withImage();
  const processing = session.process();
  expect(session.busy).toBe(true);
  session.options.label = 'CHANGED AFTERWARDS';
  await processing;
  expect(marks[0]!.label).not.toBe('CHANGED AFTERWARDS');
  expect(() => structuredClone(marks[0])).not.toThrow();
  expect(session.busy).toBe(false);
  expect(session.status).toBe(french.status.exportReady);
});

test('a preview interrupted by processing is requested again afterwards', async () => {
  const { session, previews } = harness();
  session.selectSource(image());
  flushSync();
  expect(session.previewLoading).toBe(true);
  const processing = session.process();
  flushSync();
  expect(session.previewLoading).toBe(false);
  expect(previews).toHaveLength(0);
  await processing;
  flushSync();
  await settle();
  expect(previews).toHaveLength(1);
  expect(session.status).toBe(french.status.exportReady);
});

test('a refused file keeps the current document and says why', async () => {
  const { session } = await withImage();
  const current = session.source;
  session.selectSource(new File(['GIF89a'], 'animation.gif', { type: 'image/gif' }));
  expect(session.error).toBe(french.files.unsupportedImage);
  expect(session.source).toBe(current);
});

test('verification reports the outcome', async () => {
  const { session } = await withImage();
  session.mode = 'verify';
  flushSync();
  await session.process();
  expect(session.outcome).toEqual(report);
  expect(session.status).toBe(french.status.detected);
});

test('disposal releases the original, the preview and the export, and the engine', async () => {
  const { session, isDisposed } = await withImage();
  await session.process();
  flushSync();
  const urls = [session.originalUrl, session.previewUrl, session.outputUrl];
  expect(urls.every(url => url.startsWith('blob:'))).toBe(true);
  const revoked = spyOn(URL, 'revokeObjectURL');
  session.dispose();
  expect(revoked.mock.calls).toEqual(urls.map(url => [url]));
  expect(isDisposed()).toBe(true);
  revoked.mockRestore();
});

/** A session showing the refusal of a label over capacity. */
async function withRefusedPreview() {
  const context = await withImage();
  context.session.options.label = 'x'.repeat(MAX_LABEL_CHARACTERS + 1);
  flushSync();
  await settle();
  expect(context.session.previewError).toBe(french.failures.engine.LabelTooLong);
  return context;
}

test('a preview refusal goes with the text that caused it, and the text is then missing', async () => {
  const { session } = await withRefusedPreview();
  expect(session.textMissing).toBe(false);
  session.options.label = '';
  flushSync();
  expect(session.previewError).toBe('');
  expect(session.textMissing).toBe(true);
});

test('a preview refusal does not follow into verification, and returns with its cause', async () => {
  const { session } = await withRefusedPreview();
  session.mode = 'verify';
  flushSync();
  expect(session.previewError).toBe('');
  session.mode = 'mark';
  flushSync();
  await settle();
  expect(session.previewError).toBe(french.failures.engine.LabelTooLong);
});

test('no text is missing while the first preview waits for the processing', async () => {
  const { session } = harness();
  session.selectSource(image());
  flushSync();
  const processing = session.process();
  flushSync();
  expect([session.previewUrl, session.previewLoading, session.textMissing]).toEqual(['', false, false]);
  await processing;
});

test('a file that can no longer be read has its own text, for the image and for the font', async () => {
  const { session } = harness();
  session.selectSource(new GoneFile([png], 'document.png', { type: 'image/png' }));
  flushSync();
  await settle();
  expect(session.previewError).toBe(french.failures.fileRead.image);
  await session.process();
  expect(session.error).toBe(french.failures.fileRead.image);
  session.selectSource(image());
  session.selectFont(new GoneFile([png], 'font.ttf'));
  flushSync();
  await settle();
  expect(session.previewError).toBe(french.failures.fileRead.font);
  await session.process();
  expect(session.error).toBe(french.failures.fileRead.font);
});

test('a save starts with no status, so that its result is written anew', async () => {
  const { session, engine } = await withImage();
  await session.process();
  flushSync();
  await session.save();
  expect(session.status).toBe(french.status.saved);
  const held = Promise.withResolvers<'saved'>();
  engine.save = () => held.promise;
  const saving = session.save();
  expect(session.status).toBe('');
  held.reject(new Error('synthetic save failure'));
  await saving;
  // The status of the export does not come back beside the failure.
  expect([session.status, session.error]).toEqual(['', french.failures.unexpected('Error: synthetic save failure')]);
});
