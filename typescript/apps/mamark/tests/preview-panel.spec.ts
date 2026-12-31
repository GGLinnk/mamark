import { expect, test, type Page } from '@playwright/test';
import { syntheticPng } from './synthetic';

// The engine file is intercepted below, which a service worker would serve instead.
test.use({ serviceWorkers: 'block' });

const PREVIEW = 'Prévisualisation du document';
const TEXT_REQUEST = 'Renseignez le texte pour afficher l’aperçu.';

async function chooseImage(page: Page): Promise<void> {
  await page.locator('#image-picker').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
}

test('a preview refusal leaves with its cause and with its mode', async ({ page }) => {
  await page.goto('/');
  await chooseImage(page);
  const panel = page.getByRole('region', { name: PREVIEW });
  const label = page.locator('#mark-label');
  const refusal = 'Le texte du filigrane dépasse 240 caractères.';
  await label.fill('x'.repeat(241));
  await expect(panel.getByRole('alert')).toHaveText(refusal);
  await label.fill('');
  await expect(panel.getByRole('alert')).toHaveCount(0);
  await expect(panel.getByText(TEXT_REQUEST)).toBeVisible();
  await label.fill('x'.repeat(241));
  await expect(panel.getByRole('alert')).toHaveText(refusal);
  await page.getByRole('button', { name: 'Vérifier un filigrane', exact: true }).click();
  await expect(panel.getByRole('alert')).toHaveCount(0);
});

test('the panel asks for no text while the first preview waits for the processing', async ({ page, context }) => {
  let release = () => {};
  const held = new Promise<void>(resolve => { release = resolve; });
  await context.route('**/*.wasm', async route => {
    await held;
    await route.continue();
  });
  await page.goto('/');
  await chooseImage(page);
  await page.getByRole('button', { name: 'Générer le PNG protégé', exact: true }).click();
  await expect(page.getByText('Traitement local en cours…')).toBeVisible();
  await expect(page.getByAltText('Prévisualisation visible', { exact: true })).toHaveCount(0);
  await expect(page.getByText(TEXT_REQUEST)).toHaveCount(0);
  release();
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeVisible();
});
