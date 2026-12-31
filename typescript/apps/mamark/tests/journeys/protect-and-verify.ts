import { expect, type Locator, type Page, type TestInfo } from '@playwright/test';
import { syntheticPng } from '../synthetic';

/** The secret of the synthetic document. */
export const DOCUMENT_KEY = 'synthetic-browser-secret-0123456789abcdef';

const DOCUMENT_LABEL = 'COPIE / ENTREPRISE SYNTHETIQUE';

/** Writes the message and the key, chooses the synthetic image and returns its shown preview. */
export async function openSyntheticDocument(page: Page): Promise<Locator> {
  await page.getByLabel('Texte visible et destinataire').fill(DOCUMENT_LABEL);
  await page.locator('#secret-key').fill(DOCUMENT_KEY);
  await page.locator('#image-picker').setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  const preview = page.getByAltText('Prévisualisation visible', { exact: true });
  await expect(preview).toBeVisible();
  await expect.poll(() => preview.evaluate((image: HTMLImageElement) => image.complete && image.naturalWidth > 0))
    .toBe(true);
  return preview;
}

/** Protects the chosen image, saves the PNG and returns its bytes. */
export async function exportProtectedPng(page: Page, testInfo: TestInfo): Promise<Uint8Array> {
  await page.getByRole('button', { name: 'Générer le PNG protégé', exact: true }).click();
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeVisible();
  const downloadEvent = page.waitForEvent('download');
  await page.getByRole('button', { name: 'Enregistrer le PNG', exact: true }).click();
  const download = await downloadEvent;
  const outputPath = testInfo.outputPath('marked-synthetic.png');
  await download.saveAs(outputPath);
  return new Uint8Array(await Bun.file(outputPath).arrayBuffer());
}

/** Checks a protected PNG with the message and the key in place, and expects its mark to be found. */
export async function verifyProtectedPng(page: Page, png: Uint8Array): Promise<void> {
  await page.getByRole('button', { name: 'Vérifier un filigrane', exact: true }).click();
  await page.locator('#image-picker')
    .setInputFiles({ name: 'marked.png', mimeType: 'image/png', buffer: Buffer.from(png) });
  await page.getByRole('button', { name: 'Vérifier l’image', exact: true }).click();
  await expect(page.getByRole('heading', { name: 'Filigrane détecté', exact: true })).toBeVisible();
}
