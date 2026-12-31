import { expect, test, type Locator } from '@playwright/test';
import { syntheticPng } from './synthetic';

/** Where an element sits in the document, whatever the scroll position. */
async function position(target: Locator): Promise<{ top: number; height: number }> {
  return target.evaluate(element => {
    const box = element.getBoundingClientRect();
    return { top: Math.round(box.top + window.scrollY), height: Math.round(box.height) };
  });
}

test('messages and results appear and disappear without moving what surrounds them', async ({ page }) => {
  await page.goto('/');
  const footer = page.locator('footer');
  const action = page.getByRole('button', { name: 'Générer le PNG protégé', exact: true });
  const picker = page.locator('#image-picker');
  await picker.setInputFiles({
    name: 'synthetic.png', mimeType: 'image/png', buffer: Buffer.from(await syntheticPng()),
  });
  await expect(page.getByAltText('Prévisualisation visible', { exact: true })).toBeVisible();
  const rest = { footer: await position(footer), action: await position(action) };
  const unmoved = async () => {
    expect({ footer: await position(footer), action: await position(action) }).toEqual(rest);
  };

  await picker.setInputFiles({ name: 'animation.gif', mimeType: 'image/gif', buffer: Buffer.from('GIF89a') });
  await expect(page.getByRole('alert')).toHaveText('Formats pris en charge : PNG, JPEG et WebP.');
  await unmoved();

  await action.click();
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeVisible();
  await expect(page.getByRole('status').filter({ hasText: 'Export prêt.' })).toBeVisible();
  await unmoved();

  await page.locator('#opacity').fill('0.6');
  await expect(page.getByAltText('Export protégé', { exact: true })).toBeHidden();
  await unmoved();
});

test('the recipient errors and the chosen font leave the fields below them in place', async ({ page }) => {
  await page.goto('/');
  const composition = page.getByText('Composition variable');
  const beforeFont = await position(composition);
  await page.locator('#font-picker').setInputFiles({
    name: 'synthetic-font.ttf', mimeType: 'font/ttf', buffer: Buffer.from('synthetic'),
  });
  await expect(page.getByRole('button', { name: 'Retirer la police', exact: true })).toBeVisible();
  expect(await position(composition)).toEqual(beforeFont);

  await page.getByLabel('Mode du message').selectOption('recipient');
  const message = page.locator('#mark-label');
  await expect(page.getByText('Renseignez le destinataire et la finalité.')).toBeVisible();
  const incomplete = await position(message);
  await page.getByLabel('Destinataire', { exact: true }).fill('Organisme test');
  await page.getByLabel('Finalité', { exact: true }).fill('Location');
  await expect(page.getByText('Renseignez le destinataire et la finalité.')).toBeHidden();
  expect(await position(message)).toEqual(incomplete);
  await page.getByLabel('Référence (facultative)').fill('R'.repeat(240));
  await expect(page.getByText('Rien n’a été tronqué.')).toBeVisible();
  expect(await position(message)).toEqual(incomplete);
});

test('a preview failure is laid over the preview, and its progress takes no room', async ({ page }) => {
  await page.goto('/');
  await page.locator('#image-picker').setInputFiles({
    name: 'broken.png', mimeType: 'image/png', buffer: Buffer.from('not a png'),
  });
  const failure = page.getByRole('alert');
  await expect(failure).toBeVisible();
  const panel = page.getByRole('region', { name: 'Prévisualisation du document' });
  const withFailure = await position(panel);
  await failure.evaluate(element => element.remove());
  expect(await position(panel)).toEqual(withFailure);
  // The progress badge is laid over the heading, so showing it cannot wrap the heading.
  const badge = panel.getByRole('status').first();
  await expect(badge).toHaveCSS('position', 'absolute');
});
