import { expect, test } from '@playwright/test';
import { syntheticPng } from './synthetic';

test('preview, settings, export and verification work in the real browser', async ({ page }, testInfo) => {
  const failures: string[] = [];
  page.on('pageerror', error => failures.push(error.message));
  page.on('request', request => {
    const url = request.url();
    if (/^https?:/.test(url) && !url.startsWith('http://127.0.0.1:4173/')) {
      failures.push(`Unexpected network request: ${url}`);
    }
  });
  await page.goto('/');
  await page.getByLabel('Texte visible et destinataire').fill('COPIE / ENTREPRISE SYNTHETIQUE');
  const key = 'synthetic-browser-secret-0123456789abcdef';
  await page.locator('#secret-key').fill(key);
  await page.locator('#image-picker').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  const preview = page.getByAltText('Prévisualisation visible', { exact: true });
  await expect(preview).toBeVisible();
  await expect.poll(() => preview.evaluate((image: HTMLImageElement) => image.complete && image.naturalWidth > 0))
    .toBe(true);
  const first = await preview.getAttribute('src');
  await page.locator('#opacity').evaluate((input: HTMLInputElement) => {
    input.value = '0.65'; input.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await expect(preview).not.toHaveAttribute('src', first!);
  const changed = await preview.getAttribute('src');
  await page.locator('#secret-key').fill('another-synthetic-browser-secret-0123456789');
  await page.waitForTimeout(400);
  expect(await preview.getAttribute('src')).toBe(changed);
  await page.locator('#secret-key').fill(key);
  await page.getByRole('button', { name: 'Comparer', exact: true }).click();
  await expect(page.getByAltText('Document original', { exact: true })).toBeVisible();
  await expect(preview).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('visible-preview.png'), fullPage: true });

  await page.getByRole('button', { name: 'Générer le PNG protégé', exact: true }).click();
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeVisible();
  const downloadEvent = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Enregistrer le PNG', exact: true }).click();
  const download = await downloadEvent;
  const outputPath = testInfo.outputPath('marked-synthetic.png');
  await download.saveAs(outputPath);
  const marked = await Bun.file(outputPath).arrayBuffer();
  expect(Array.from(new Uint8Array(marked).slice(0, 8))).toEqual([137, 80, 78, 71, 13, 10, 26, 10]);

  await page.getByRole('button', { name: 'Vérifier un filigrane', exact: true }).click();
  await page.locator('#image-picker')
    .setInputFiles({ name: 'marked.png', mimeType: 'image/png', buffer: Buffer.from(marked) });
  await page.getByRole('button', { name: 'Vérifier l’image', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Filigrane détecté', exact: true })).toBeVisible();
  await page.locator('#secret-key').fill('wrong-synthetic-browser-secret-0123456789');
  await page.getByRole('button', { name: 'Vérifier l’image', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Filigrane non détecté', exact: true })).toBeVisible();
  expect(failures).toEqual([]);
});

test('the installed web shell reloads offline without persisting documents', async ({ page, context, browserName }) => {
  test.skip(browserName !== 'chromium', 'Service-worker lifecycle checked separately in Chromium');
  await page.goto('/');
  await page.evaluate(() => navigator.serviceWorker.ready);
  await expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller)).toBe(true);
  await context.setOffline(true);
  await page.reload();
  await expect(page.getByRole('heading', { name: 'Vos documents. Votre contrôle.' })).toBeVisible();
  expect(await page.evaluate(() => localStorage.length)).toBe(0);
  expect(await page.evaluate(() => sessionStorage.length)).toBe(0);
  await context.setOffline(false);
});
