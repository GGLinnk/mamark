import { afterAll, beforeAll, expect, test } from 'bun:test';
import { realpath, rm } from 'node:fs/promises';
import type { AddressInfo } from 'node:net';
import { createServer, type ViteDevServer } from 'vite';

const INTERFACE = Bun.fileURLToPath(new URL('..', import.meta.url));
const REPOSITORY = Bun.fileURLToPath(new URL('../../../..', import.meta.url));
const SECRET = 'synthetic-probe-that-no-request-is-given';
const PROBE = `probe-${crypto.randomUUID()}`;
/** Longest the server may take to start and answer, on a busy machine. */
const PATIENCE_MS = 120_000;

/** Files a key or a setting could lie in; `.gitignore` hides each of them. */
const HIDDEN = [
  `${REPOSITORY}${PROBE}.keystore`,
  `${REPOSITORY}rust/${PROBE}.jks`,
  `${INTERFACE}${PROBE}.p12`,
  `${INTERFACE}src/${PROBE}.keystore`,
  `${INTERFACE}src/.env.${PROBE}`,
];

let server: ViteDevServer;
let origin: string;

beforeAll(async () => {
  for (const file of HIDDEN) await Bun.write(file, SECRET);
  server = await createServer({
    configFile: `${INTERFACE}vite.config.ts`, root: INTERFACE, mode: 'native', logLevel: 'silent',
    // A port of the system, so that a development server already running is left alone.
    server: { port: 0, strictPort: false },
  });
  await server.listen();
  origin = `http://127.0.0.1:${(server.httpServer!.address() as AddressInfo).port}`;
}, PATIENCE_MS);

afterAll(async () => {
  await server?.close();
  for (const file of HIDDEN) await rm(file, { force: true });
});

/** The address under which the server gives a file by its path on disk. */
function byPath(file: string): string {
  return `/@fs/${encodeURI(file.replaceAll('\\', '/').replace(/^\//, ''))}`;
}

async function answer(address: string): Promise<{ status: number; text: string }> {
  const response = await fetch(origin + address);
  return { status: response.status, text: await response.text() };
}

test('the page, its modules and a package are given', async () => {
  const page = await answer('/');
  expect(page.status).toBe(200);
  expect(page.text).toContain('/src/main.ts');
  const main = await answer('/src/main.ts');
  expect(main.status).toBe(200);
  const imported = [...main.text.matchAll(/from "(\/[^"]+)"/g)].map(found => found[1]);
  expect(imported.length).toBeGreaterThan(0);
  for (const address of imported) expect([address, (await answer(address)).status]).toEqual([address, 200]);
  const packaged = await realpath(`${INTERFACE}node_modules/@scure/base/index.js`);
  expect((await answer(byPath(packaged))).status).toBe(200);
}, PATIENCE_MS);

test('a file the interface does not need is refused', async () => {
  const unneeded = [`${REPOSITORY}LICENSE`, `${REPOSITORY}rust/xtask/Cargo.toml`, `${INTERFACE}package.json`];
  for (const file of [...unneeded, ...HIDDEN]) {
    const inInterface = file.startsWith(INTERFACE) ? [file.slice(INTERFACE.length - 1).replaceAll('\\', '/')] : [];
    for (const address of [byPath(file), `${byPath(file)}?raw`, ...inInterface]) {
      const { status, text } = await answer(address);
      expect([address, status]).toEqual([address, 403]);
      expect(text).not.toContain(SECRET);
    }
  }
}, PATIENCE_MS);
