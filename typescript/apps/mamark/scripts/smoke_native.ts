// Acceptance of the built Tauri application through the WebdriverIO client, executed by Bun.
// The application serves its own bundled interface and its real IPC.
import { remote } from 'webdriverio';
import { base64 } from '@scure/base';
import { syntheticPng } from '../tests/synthetic';

/** Port `tauri-driver` listens on by default. */
const WEBDRIVER_PORT = 4444;
const CONNECTION_RETRIES = 2;
const SESSION_TIMEOUT_MS = 90_000;
const ELEMENT_TIMEOUT_MS = 60_000;
const ELEMENT_POLL_INTERVAL_MS = 250;
const DRIVER_EXIT_TIMEOUT_MS = 3000;
const application = Bun.fileURLToPath(new URL('../../../../target/release/mamark-app', import.meta.url));
if (!(await Bun.file(application).exists())) throw new Error('Native executable is missing');
const driver = Bun.spawn(['tauri-driver'], { stdout: 'inherit', stderr: 'inherit' });
let browser: Awaited<ReturnType<typeof remote>> | undefined;
let stage = 'create native WebDriver session';

async function screenshot(name: string): Promise<void> {
  if (!browser) return;
  await Bun.write(`test-results/${name}.png`, base64.decode(await browser.takeScreenshot()));
}

try {
  const capabilities = {
    browserName: 'wry',
    'tauri:options': { application },
    'wdio:enforceWebDriverClassic': true,
  };
  browser = await remote({
    hostname: '127.0.0.1', port: WEBDRIVER_PORT, path: '/', capabilities,
    logLevel: 'warn', connectionRetryCount: CONNECTION_RETRIES, connectionRetryTimeout: SESSION_TIMEOUT_MS,
    waitforTimeout: ELEMENT_TIMEOUT_MS, waitforInterval: ELEMENT_POLL_INTERVAL_MS,
  });
  await browser.$('#image-picker').waitForExist();
  if (!(await browser.execute(() => document.body.innerText.includes('Natif')))) {
    throw new Error('Not running the native engine');
  }

  stage = 'native Rust preview';
  await browser.execute((png: number[]) => {
    const label = document.querySelector<HTMLTextAreaElement>('#mark-label')!;
    label.value = 'COPIE / TEST NATIF SYNTHETIQUE';
    label.dispatchEvent(new Event('input', { bubbles: true }));
    const transfer = new DataTransfer();
    transfer.items.add(new File([new Uint8Array(png)], 'synthetic.png', { type: 'image/png' }));
    const picker = document.querySelector<HTMLInputElement>('#image-picker')!;
    picker.files = transfer.files;
    picker.dispatchEvent(new Event('change', { bubbles: true }));
  }, Array.from(await syntheticPng()));
  const imageReady = async (alt: string): Promise<boolean> => browser!.execute((alternative: string) => {
    const image = Array.from(document.images).find(candidate => candidate.alt === alternative);
    return !!image && image.complete && image.naturalWidth > 0;
  }, alt);
  await browser.waitUntil(() => imageReady('Prévisualisation visible'), { timeoutMsg: stage });
  const originalUrl = await browser.$('img[alt="Prévisualisation visible"]').getAttribute('src');
  await browser.execute(() => {
    const opacity = document.querySelector<HTMLInputElement>('#opacity')!;
    opacity.value = '0.7';
    opacity.dispatchEvent(new Event('input', { bubbles: true }));
  });
  stage = 'updated native preview';
  await browser.waitUntil(async () => {
    const current = await browser!.$('img[alt="Prévisualisation visible"]').getAttribute('src');
    return current !== originalUrl && await imageReady('Prévisualisation visible');
  }, { timeoutMsg: stage });
  await browser.$('button=Comparer').click();
  await screenshot('native-preview');

  stage = 'native protected export';
  await browser.$('button=Générer le PNG protégé').click();
  await browser.waitUntil(() => imageReady('Export protégé'), { timeoutMsg: stage });
  await screenshot('native-export');
  const errors = await browser.execute(() => Array.from(document.querySelectorAll('[role="alert"]'))
    .map(alert => alert.textContent).join('\n'));
  if (errors) throw new Error(errors);
  const loadsWasm = await browser.execute(() =>
    performance.getEntriesByType('resource').some(entry => entry.name.includes('.wasm')));
  if (loadsWasm) {
    throw new Error('Native application unexpectedly loaded the WASM engine');
  }
  await Bun.write('test-results/native-acceptance.json', JSON.stringify({
    passed: true, client: 'WebdriverIO', runtime: `Bun ${Bun.version}`,
    checks: ['native preview', 'preview update', 'protected export', 'no WASM fallback'],
  }, null, 2));
  console.log('PASS: real Tauri preview, updated settings and protected export');
} catch (cause) {
  await Bun.write('test-results/native-failure.txt', `Stage: ${stage}\n${String(cause)}\n`);
  try {
    await screenshot('native-failure');
  } catch (diagnosticFailure) {
    // The original failure is rethrown below.
    console.error('Failure screenshot not taken:', diagnosticFailure);
  }
  throw cause;
} finally {
  try { await browser?.deleteSession(); } finally {
    driver.kill();
    await Promise.race([driver.exited, Bun.sleep(DRIVER_EXIT_TIMEOUT_MS)]);
  }
}
