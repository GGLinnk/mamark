import { expect, test } from '@playwright/test';
import { syntheticPng } from './synthetic';

const PREVIEW = 'Prévisualisation du document';

test('a refused image is named in French in the preview and under the actions', async ({ page }) => {
  await page.goto('/');
  await page.locator('#secret-key').fill('synthetic-browser-secret-0123456789abcdef');
  await page.locator('#image-picker').setInputFiles({
    name: 'not-an-image.png', mimeType: 'image/png', buffer: Buffer.from('a text named as an image'),
  });
  const refusal = 'Formats pris en charge : PNG, JPEG et WebP.';
  await expect(page.getByRole('region', { name: PREVIEW }).getByRole('alert')).toHaveText(refusal);
  // The text is filled in, so the panel must not ask for it beside the refusal.
  await expect(page.getByText('Renseignez le texte pour afficher l’aperçu.')).toHaveCount(0);
  await page.getByRole('button', { name: 'Générer le PNG protégé', exact: true }).click();
  await expect(page.getByRole('alert')).toHaveText([refusal, refusal]);
});

test('a setting only the engine refuses is named in French', async ({ page }) => {
  await page.goto('/');
  // U+0085 is blank for the engine, and no white space for the interface.
  await page.locator('#mark-label').fill('\u0085');
  await page.locator('#image-picker').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  await expect(page.getByRole('region', { name: PREVIEW }).getByRole('alert'))
    .toHaveText('Le texte du filigrane est vide.');
});
