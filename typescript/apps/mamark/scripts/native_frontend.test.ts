import { expect, test } from 'bun:test';
import { rm } from 'node:fs/promises';
import { ENTRY_ASSET, ICON_DIRECTORY, FRONTEND_DIRECTORY, MANIFEST_FILE } from './native_frontend/asset_manifest';
import { record } from './native_frontend/record';
import { verify } from './native_frontend/verify';

async function fixture(testCase: (root: string) => Promise<void>) {
  const root = `${Bun.env.RUNNER_TEMP || Bun.env.TMPDIR || Bun.env.TEMP || '/tmp'}/mamark-ui-${crypto.randomUUID()}`;
  // Bun.write creates parent directories; this is synthetic content, never a document.
  await Bun.write(`${root}/${ENTRY_ASSET}`, '<html>synthetic</html>');
  await Bun.write(`${root}/${ICON_DIRECTORY}/icon.ico`, 'synthetic-icon');
  try { await testCase(root); }
  finally { await rm(root, { recursive: true, force: true }); }
}

test('valid bundle is reused and different commits are refused', () => fixture(async root => {
  await record(root, 'a'.repeat(40));
  await verify(root, 'a'.repeat(40));
  await expect(verify(root, 'b'.repeat(40))).rejects.toThrow('another commit');
}));

test('modified and additional files invalidate the bundle', () => fixture(async root => {
  await record(root, 'a'.repeat(40));
  await Bun.write(`${root}/${ENTRY_ASSET}`, 'changed');
  await expect(verify(root, 'a'.repeat(40))).rejects.toThrow('changed');
  await record(root, 'a'.repeat(40));
  await Bun.write(`${root}/${FRONTEND_DIRECTORY}/dist/unexpected.js`, 'unexpected');
  await expect(verify(root, 'a'.repeat(40))).rejects.toThrow('extra');
}));

test('invalid paths and incomplete bundles fail closed', () => fixture(async root => {
  await record(root, 'a'.repeat(40));
  const manifest = await Bun.file(`${root}/${MANIFEST_FILE}`).json();
  manifest.assets[0].path = `${FRONTEND_DIRECTORY}/dist/../../private.key`;
  await Bun.write(`${root}/${MANIFEST_FILE}`, JSON.stringify(manifest));
  await expect(verify(root, 'a'.repeat(40))).rejects.toThrow('Invalid');
  manifest.assets = [];
  await Bun.write(`${root}/${MANIFEST_FILE}`, JSON.stringify(manifest));
  await expect(verify(root, 'a'.repeat(40))).rejects.toThrow('Incomplete');
}));
