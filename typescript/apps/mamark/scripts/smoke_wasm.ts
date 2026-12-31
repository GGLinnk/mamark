// Exercise the distributed WASM API in Bun, including visible-preview parity.
import { engineFailure } from '../src/lib/engine/error/engine-failure';
import { ERROR_CODES } from '../src/lib/engine/error/error-codes';
import type { Verification } from '../src/lib/engine/verification';
import init, { mark_png, preview_png, verify_mark } from '../src/lib/wasm/pkg/mamark_wasm.js';
import { syntheticPng } from '../tests/synthetic';

const engineModule = new URL('../src/lib/wasm/pkg/mamark_wasm_bg.wasm', import.meta.url);
await init({ module_or_path: await Bun.file(engineModule).arrayBuffer() });

function assert(condition: boolean, message: string): asserts condition {
  if (!condition) throw new Error(message);
}

/** The number of the cause the package throws for a request it refuses. */
function refusal(request: () => unknown): number {
  try {
    request();
  } catch (thrown) {
    const failure = engineFailure(thrown);
    assert(failure !== undefined, `A refusal without a cause number: ${String(thrown)}`);
    return failure.code;
  }
  throw new Error('A request that must be refused was accepted');
}

const input = await syntheticPng();
const original = input.slice();
const visible = {
  label: 'COPY FOR SYNTHETIC TEST COMPANY ONLY',
  opacity: 0.42,
  density: 3,
  font_size: 32,
  crossed: true,
};
const options = { ...visible, key: 'not-a-real-secret-key-for-ci-0123456789', invisible: true };
const emptyFont = new Uint8Array();
const preview = preview_png(input, JSON.stringify({ ...visible, max_edge: 1600 }), emptyFont);
const plain = mark_png(input, JSON.stringify({ ...visible, key: '', invisible: false }), emptyFont);
assert(preview.length === plain.length && preview.every((byte, index) => byte === plain[index]),
  'WASM preview differs from a visible-only export');
assert(refusal(() => preview_png(input, JSON.stringify({ ...visible, key: options.key }), emptyFont))
  === ERROR_CODES.UnreadableOptions, 'Preview accepted a secret outside its contract');
assert(refusal(() => preview_png(new TextEncoder().encode('plain text'), JSON.stringify(visible), emptyFont))
  === ERROR_CODES.UnsupportedFormat, 'A text was taken for an image');
assert(refusal(() => mark_png(input, JSON.stringify({ ...options, key: 'short' }), emptyFont))
  === ERROR_CODES.KeyTooShort, 'A short key was not named');

const marked = mark_png(input, JSON.stringify(options), emptyFont);
assert([137, 80, 78, 71, 13, 10, 26, 10].every((byte, index) => marked[index] === byte), 'Output is not PNG');
const verify = (image: Uint8Array, label: string, key: string): Verification =>
  JSON.parse(verify_mark(image, label, key)) as Verification;
assert(verify(marked, options.label, options.key).detected === true, 'Valid identity rejected');
const otherKey = 'different-secret-key-for-ci-0123456789';
assert(verify(marked, options.label, otherKey).detected === false, 'Wrong key accepted');
assert(verify(marked, 'WRONG RECIPIENT', options.key).detected === false, 'Wrong label accepted');
assert(verify(input, options.label, options.key).detected === false, 'Unmarked source accepted');
assert(input.length === original.length && input.every((byte, index) => byte === original[index]), 'Source mutated');
console.log('PASS: WASM preview/export parity, numbered refusals, mark, verify and wrong identity rejection (Bun)');
