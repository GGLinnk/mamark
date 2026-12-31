import { expect, test } from '@playwright/test';
import {
  DOCUMENT_KEY, exportProtectedPng, openSyntheticDocument, verifyProtectedPng,
} from './journeys/protect-and-verify';

/** Longer than the delay of a preview, so that one the key started would have replaced the shown one. */
const PREVIEW_SETTLE_MS = 400;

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
  const preview = await openSyntheticDocument(page);
  const first = await preview.getAttribute('src');
  await page.locator('#opacity').evaluate((input: HTMLInputElement) => {
    input.value = '0.65'; input.dispatchEvent(new Event('input', { bubbles: true }));
  });
  await expect(preview).not.toHaveAttribute('src', first!);
  const changed = await preview.getAttribute('src');
  await page.locator('#secret-key').fill('another-synthetic-browser-secret-0123456789');
  await page.waitForTimeout(PREVIEW_SETTLE_MS);
  expect(await preview.getAttribute('src')).toBe(changed);
  await page.locator('#secret-key').fill(DOCUMENT_KEY);
  await page.getByRole('button', { name: 'Comparer', exact: true }).click();
  await expect(page.getByAltText('Document original', { exact: true })).toBeVisible();
  await expect(preview).toBeVisible();
  await page.screenshot({ path: testInfo.outputPath('visible-preview.png'), fullPage: true });

  const marked = await exportProtectedPng(page, testInfo);
  expect(Array.from(marked.slice(0, 8))).toEqual([137, 80, 78, 71, 13, 10, 26, 10]);

  await verifyProtectedPng(page, marked);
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
