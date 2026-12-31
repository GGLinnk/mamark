import { expect, test, type Locator } from '@playwright/test';
import { syntheticPng } from './synthetic';

/** Clicks a file field and reads its value before the dialog can answer. */
async function click(field: Locator): Promise<string> {
  return field.evaluate((input: HTMLInputElement) => {
    input.click();
    return input.value;
  });
}

test('the page status is written into a region that is already there', async ({ page }) => {
  await page.goto('/');
  // Kept by identity: a screen reader announces a change inside a region it already knows.
  const region = await page.locator('main [data-message="status"]').elementHandle();
  expect(await region!.evaluate(element => [element.getAttribute('role'), element.textContent]))
    .toEqual(['status', '']);
  await page.locator('#image-picker').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  await page.getByRole('button', { name: 'Générer le PNG protégé', exact: true }).click();
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeVisible();
  expect(await region!.evaluate(element => [element.isConnected, element.textContent]))
    .toEqual([true, 'Export prêt. Conservez la clé séparément du document.']);
});

test('the font field names no font that is not used, and takes the same file again', async ({ page }) => {
  await page.goto('/');
  const field = page.locator('#font-picker');
  const font = { name: 'synthetic-font.ttf', mimeType: 'font/ttf', buffer: Buffer.from('synthetic') };
  await field.setInputFiles(font);
  await page.getByRole('button', { name: 'Retirer la police', exact: true }).click();
  await expect(field).toHaveValue('');

  await field.setInputFiles({ ...font, buffer: Buffer.alloc(8 * 1024 * 1024 + 1) });
  await expect(page.getByRole('alert')).toHaveText('Police trop volumineuse (8 Mio maximum).');
  await expect(field).toHaveValue('');

  await field.setInputFiles(font);
  await expect(field).not.toHaveValue('');
  // Emptied on the click, so that choosing the same file again is a change.
  expect(await click(field)).toBe('');
});

test('a cancelled font dialog leaves the field naming the font in use', async ({ page }) => {
  await page.goto('/');
  const field = page.locator('#font-picker');
  await field.setInputFiles({ name: 'synthetic-font.ttf', mimeType: 'font/ttf', buffer: Buffer.from('synthetic') });
  await click(field);
  // Sent here because only the automated dialog of Firefox cancels by itself.
  await field.dispatchEvent('cancel');
  expect(await field.evaluate((input: HTMLInputElement) => input.files?.[0]?.name)).toBe('synthetic-font.ttf');
  expect(await click(field)).toBe('');
});
