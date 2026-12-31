import { expect, test } from '@playwright/test';
import { syntheticPng } from './synthetic';

test('the main actions are reached from the keyboard without taking over typing', async ({ page }) => {
  await page.goto('/');
  const label = page.locator('#mark-label');

  await label.focus();
  let choosers = 0;
  page.on('filechooser', () => { choosers++; });
  await page.keyboard.press('Alt+Shift+O');
  await label.blur();
  const chooser = page.waitForEvent('filechooser');
  await page.keyboard.press('Alt+Shift+O');
  await (await chooser).setFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  expect(choosers).toBe(1);
  await expect(page.getByAltText('Prévisualisation visible', { exact: true })).toBeVisible();

  const text = await label.inputValue();
  await label.focus();
  await page.keyboard.press('Control+Enter');
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeVisible();
  expect(await label.inputValue()).toBe(text);

  const download = page.waitForEvent('download');
  await page.keyboard.press('Control+Shift+Enter');
  expect((await download).suggestedFilename()).toBe('mamark-synthetic.png');
});

test('each shortcut is announced on the control of its action', async ({ page }) => {
  await page.goto('/');
  const generate = page.getByRole('button', { name: 'Générer le PNG protégé', exact: true });
  await expect(generate).toHaveAttribute('aria-keyshortcuts', 'Control+Enter Meta+Enter');
  await expect(generate).toHaveAttribute('title', 'Ctrl+Entrée');
  await expect(page.locator('#image-picker')).toHaveAttribute('aria-keyshortcuts', 'Alt+Shift+O');
});

test('the shortcuts are listed where there is a keyboard', async ({ page }) => {
  await page.goto('/');
  const touch = await page.evaluate(() => matchMedia('(pointer: coarse)').matches);
  await expect(page.getByText('Raccourcis clavier')).toBeVisible({ visible: !touch });
});
