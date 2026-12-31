// Acceptance of the installed APK, through its WebView and the Rust IPC.
// The image is injected as a synthetic File, so the file provider picker stays unverified.
import { _android as android, expect, type Page } from '@playwright/test';
import { syntheticPng } from '../tests/synthetic';
import { renderedPng } from '../tests/rendered-image';
import tauriConfiguration from '../../../../rust/apps/mamark-app/tauri.conf.json';

const APP_ID = tauriConfiguration.identifier;
/** The emulator is slow to start and to render on a hosted runner. */
const EMULATOR_TIMEOUT_MS = 60_000;
const WARM_PREVIEW_TIMEOUT_MS = 10_000;
/** `KEYCODE_BACK` of Android. */
const BACK_KEY_CODE = 4;
const artifactDir = Bun.argv[2];
if (!artifactDir) throw new Error('Usage: bun scripts/smoke_android.ts /path/to/apk-artifact');
const apks = Array.from(new Bun.Glob('**/*.apk').scanSync({ cwd: artifactDir, absolute: true }));
const apk = apks.find(path => /x86_64/i.test(path)) ?? apks.find(path => /universal/i.test(path));
if (!apk) throw new Error('No x86_64 or universal Android APK in this run');
async function emulator() {
  const found = (await android.devices()).find(device => device.serial().startsWith('emulator-'));
  if (!found) throw new Error('No Android emulator detected; never install on a personal device');
  return found;
}
const device = await emulator();
device.setDefaultTimeout(EMULATOR_TIMEOUT_MS);
const check = expect.configure({ timeout: EMULATOR_TIMEOUT_MS });
const failures: string[] = [];
let page: Page | undefined;
let stage = 'install debug APK';

async function screenshot(name: string): Promise<void> {
  await Bun.write(`test-results/${name}.png`, await device.screenshot());
}

async function foreground(): Promise<string> {
  return (await device.shell('dumpsys window | grep "mCurrentFocus="')).toString();
}

async function selectSynthetic(bytes: Uint8Array): Promise<void> {
  await page!.evaluate(png => {
    const input = document.querySelector<HTMLInputElement>('#image-picker');
    if (!input) throw new Error('Image input missing');
    const transfer = new DataTransfer();
    transfer.items.add(new File([new Uint8Array(png)], 'synthetic.png', { type: 'image/png' }));
    input.files = transfer.files;
    input.dispatchEvent(new Event('change', { bubbles: true }));
  }, Array.from(bytes));
}

try {
  await device.installApk(apk);
  await device.shell(`am start -W -n ${APP_ID}/.MainActivity`);
  stage = 'connect to foreground native WebView';
  page = await (await device.webView({ pkg: APP_ID })).page();
  page.setDefaultTimeout(EMULATOR_TIMEOUT_MS);
  page.on('pageerror', error => failures.push(error.message));
  await check.poll(foreground).toContain(APP_ID);
  await check(page.getByRole('heading', { name: 'Vos documents. Votre contrôle.' })).toBeVisible();
  const transport = await page.evaluate(async () => {
    return (window as unknown as {
      __TAURI_INTERNALS__: { invoke(command: string): Promise<unknown> };
    }).__TAURI_INTERNALS__.invoke('native_transport');
  });
  check(transport).toEqual({ version: 1, requestEncoding: 'base64' });

  stage = 'visible preview through Android JSON IPC';
  await page.locator('#mark-label').fill('COPIE / TEST ANDROID SYNTHETIQUE');
  const key = 'synthetic-android-test-secret-0123456789';
  await page.locator('#secret-key').fill(key);
  await page.locator('#secret-key').evaluate((input: HTMLInputElement) => input.blur());
  await selectSynthetic(await syntheticPng());
  const preview = page.getByAltText('Prévisualisation visible', { exact: true });
  await check(preview).toBeVisible();
  await check.poll(() => preview.evaluate((image: HTMLImageElement) => image.complete && image.naturalWidth > 0))
    .toBe(true);
  const initialPreview = await preview.getAttribute('src');
  await page.locator('#opacity').evaluate((input: HTMLInputElement) => {
    input.value = '0.63'; input.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await check(preview).not.toHaveAttribute('src', initialPreview!);
  await check.poll(() => preview.evaluate((image: HTMLImageElement) => image.complete && image.naturalWidth > 0))
    .toBe(true);
  await preview.scrollIntoViewIfNeeded();
  // A DOM assertion behind a launcher/ANR dialog is not visible UI acceptance.
  await check.poll(foreground).toContain(APP_ID);
  await screenshot('android-preview');
  console.log('PASS: Android visible preview and settings update');

  stage = 'warm preview latency measurement';
  // Measure real input -> completed image decode in the installed WebView.
  // This small synthetic fixture is not a large-photo performance guarantee.
  const warmPreviewMs = await page.evaluate(async (timeout: number) => {
    const input = document.querySelector<HTMLInputElement>('#opacity')!;
    const image = document.querySelector<HTMLImageElement>('img[alt="Prévisualisation visible"]')!;
    const samples: number[] = [];
    for (const opacity of [.35, .4, .45, .5, .55]) {
      const old = image.src;
      const start = performance.now();
      await new Promise<void>((resolve, reject) => {
        const timer = setTimeout(() => {
          observer.disconnect();
          reject(new Error('Warm preview timed out'));
        }, timeout);
        const observer = new MutationObserver(() => {
          if (image.src === old) return;
          observer.disconnect();
          image.decode().then(
            () => { clearTimeout(timer); resolve(); },
            error => { clearTimeout(timer); reject(error); },
          );
        });
        observer.observe(image, { attributes: true, attributeFilter: ['src'] });
        input.value = String(opacity);
        input.dispatchEvent(new Event('input', { bubbles: true }));
      });
      samples.push(performance.now() - start);
    }
    return samples;
  }, WARM_PREVIEW_TIMEOUT_MS);

  stage = 'protected export and displayed-pixel roundtrip';
  await page.getByRole('button', { name: 'Générer le PNG protégé', exact: true }).click();
  const exported = page.getByAltText('Export protégé', { exact: true });
  await check(exported).toBeVisible();
  // Do not fetch a blob URL forbidden by connect-src or relax the production CSP.
  const output = Uint8Array.from(await exported.evaluate(renderedPng));
  check(Array.from(output.subarray(0, 8))).toEqual([137, 80, 78, 71, 13, 10, 26, 10]);

  stage = 'native save dialog and cancellation';
  await page.getByRole('button', { name: 'Enregistrer le PNG', exact: true }).click();
  await check.poll(foreground).toContain('documentsui');
  await screenshot('android-save-dialog');
  await device.shell(`input keyevent ${BACK_KEY_CODE}`);
  await check.poll(foreground).toContain(APP_ID);
  await check(page.getByRole('status').filter({ hasText: 'Enregistrement annulé.' })).toBeVisible();

  stage = 'rendered-image verification and wrong-key rejection';
  await page.getByRole('button', { name: 'Vérifier un filigrane', exact: true }).click();
  await selectSynthetic(output);
  await page.getByRole('button', { name: 'Vérifier l’image', exact: true }).click();
  await check(page.getByRole('heading', { name: 'Filigrane détecté', exact: true })).toBeVisible();
  await page.locator('#secret-key').fill(`${key}-wrong`);
  await page.getByRole('button', { name: 'Vérifier l’image', exact: true }).click();
  await check(page.getByRole('heading', { name: 'Filigrane non détecté', exact: true })).toBeVisible();
  await check(page.getByRole('alert')).toHaveCount(0);
  check(failures).toEqual([]);
  await Bun.write('test-results/android-acceptance.json', JSON.stringify({
    passed: true, transport, warmPreviewMs, runtime: `Bun ${Bun.version}`,
    checks: [
      'foreground preview', 'preview update', 'mark', 'native save dialog', 'save cancellation',
      'rendered-pixel verification', 'wrong key',
    ],
    scope: 'APK/WebView/Rust IPC with synthetic File input. No provider-picker or saved-file-byte assertion.',
  }, null, 2));
  console.log('PASS: real Android APK preview, export, save dialog and pixel-roundtrip verification');
} catch (error) {
  await Bun.write('test-results/android-failure.txt', `Stage: ${stage}\n${String(error)}\n`);
  try {
    await screenshot('android-failure');
    await Bun.write('test-results/android-window.txt', await device.shell('dumpsys window'));
  } catch (diagnosticFailure) {
    // The original failure is rethrown below.
    console.error('Failure diagnostics not collected:', diagnosticFailure);
  }
  throw error;
} finally {
  await device.shell(`am force-stop ${APP_ID}`).catch(cause => console.error('Application not stopped:', cause));
  await device.close();
}
