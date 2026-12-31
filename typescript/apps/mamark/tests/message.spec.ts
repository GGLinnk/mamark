import { expect, test } from '@playwright/test';
import { syntheticPng } from './synthetic';

test('recipient fields remain complete and visual variation changes the rendered preview', async ({ page }) => {
  const errors: string[] = [];
  page.on('pageerror', error => errors.push(error.message));
  await page.goto('/');
  const originalText = await page.locator('#mark-label').inputValue();
  await page.getByLabel('Mode du message').selectOption('recipient');
  await page.getByLabel('Destinataire', { exact: true }).fill('Organisme test');
  await page.getByLabel('Finalité', { exact: true }).fill('Location');
  await page.getByLabel('Nom du titulaire (facultatif)').fill('Élodie Test');
  await page.getByLabel('Valable du').fill('2026-11-07');
  await page.getByLabel('Valable au').fill('2026-12-07');
  await page.getByLabel('Référence (facultative)').fill('Dossier 42');
  await expect(page.locator('#mark-label')).toHaveValue(
    'COPIE POUR Organisme test / USAGE : Location / TITULAIRE : Élodie Test'
      + ' / DU 2026-11-07 / AU 2026-12-07 / REF : Dossier 42',
  );
  await expect(page.locator('#mark-label')).toHaveJSProperty('readOnly', true);
  await page.locator('#image-picker').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  const preview = page.getByAltText('Prévisualisation visible', { exact: true });
  await expect(preview).toBeVisible();
  const before = await preview.getAttribute('src');
  await page.getByRole('button', { name: 'Nouvelle composition', exact: true }).click();
  await expect(preview).not.toHaveAttribute('src', before!);
  await page.getByLabel('Valable au').fill('2026-11-06');
  await expect(page.getByRole('button', { name: 'Générer le PNG protégé', exact: true })).toBeDisabled();
  await page.getByLabel('Mode du message').selectOption('text');
  await expect(page.locator('#mark-label')).toHaveValue(originalText);
  await expect(page.locator('#mark-label')).toHaveJSProperty('readOnly', false);
  expect(errors).toEqual([]);
});
