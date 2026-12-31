import { cp } from 'node:fs/promises';
import { join, resolve } from 'node:path';
import { expect, test, type Page } from '@playwright/test';
import { exportProtectedPng, openSyntheticDocument, verifyProtectedPng } from '../journeys/protect-and-verify';
import { PROJECT_PATH, servePagesSite, type PagesHost } from './pages-host';

/** The built site under test: the one a publication hands to GitHub Pages, else the local build. */
const SITE_FOLDER = resolve(Bun.env.MAMARK_SITE ?? join(import.meta.dirname, '../../dist'));

const HEADING = 'Vos documents. Votre contrôle.';
/** The attribute value the page of a later publication carries. */
const NEXT_PUBLICATION = 'next';
/** The first status of a refused or failed request. */
const FIRST_ERROR_STATUS = 400;

/** Requests the site may not make: outside its path, or for a file it does not hold. */
function strayRequests(host: PagesHost) {
  return host.requests
    .filter(request => !request.path.startsWith(PROJECT_PATH) || request.status >= FIRST_ERROR_STATUS);
}

/** Waits until the service worker has the whole site, then loads the page anew for the worker to answer it. */
async function reloadOnceInstalled(page: Page): Promise<void> {
  await page.evaluate(() => navigator.serviceWorker.ready);
  await page.reload();
  await expect.poll(() => page.evaluate(() => !!navigator.serviceWorker.controller)).toBe(true);
}

test.describe('the site below the path of a GitHub Pages project', () => {
  test('loads, processes and installs without leaving its path', async ({ page, context }, testInfo) => {
    const host = servePagesSite(SITE_FOLDER);
    const origin = new URL(host.url).origin;
    const failures: string[] = [];
    page.on('pageerror', error => failures.push(error.message));
    context.on('request', request => {
      const url = request.url();
      if (/^https?:/.test(url) && !url.startsWith(`${origin}/`)) failures.push(`Request to another origin: ${url}`);
    });
    try {
      await page.goto(host.url);
      // Checked first: a wrong address leaves a blank page, which would hide its cause.
      expect(strayRequests(host)).toEqual([]);
      await expect(page.getByRole('heading', { name: HEADING })).toBeVisible();
      await openSyntheticDocument(page);
      await verifyProtectedPng(page, await exportProtectedPng(page, testInfo));

      const manifest = await page.evaluate(async () => {
        const address = document.querySelector<HTMLLinkElement>('link[rel="manifest"]')!.href;
        const content = await (await fetch(address)).json() as {
          lang: string; start_url: string; scope: string; icons: { src: string }[];
        };
        const icons = await Promise.all(content.icons.map(async icon => {
          const response = await fetch(new URL(icon.src, address));
          return { path: new URL(response.url).pathname, ok: response.ok };
        }));
        return {
          language: content.lang,
          path: new URL(address).pathname,
          start: new URL(content.start_url, address).pathname,
          scope: new URL(content.scope, address).pathname,
          icons,
        };
      });
      // The name and the description of the manifest are written in French.
      expect(manifest.language).toBe('fr');
      expect(manifest.path).toBe(`${PROJECT_PATH}manifest.webmanifest`);
      expect(manifest.start).toBe(PROJECT_PATH);
      expect(manifest.scope).toBe(PROJECT_PATH);
      expect(manifest.icons).not.toEqual([]);
      for (const icon of manifest.icons) {
        expect(icon.ok, icon.path).toBe(true);
        expect(icon.path.startsWith(PROJECT_PATH), icon.path).toBe(true);
      }

      await reloadOnceInstalled(page);
      expect(await page.evaluate(async () => (await navigator.serviceWorker.ready).scope)).toBe(host.url);
      expect(strayRequests(host)).toEqual([]);
      expect(failures).toEqual([]);
    } finally {
      await host.stop();
    }
  });

  test('opens and processes after a first visit, with nothing left to answer', async ({ page }, testInfo) => {
    // Without a cache lifetime, only the service worker holds a copy of the files.
    const host = servePagesSite(SITE_FOLDER, 'no-store');
    try {
      await page.goto(host.url);
      await reloadOnceInstalled(page);
    } finally {
      await host.stop();
    }
    await expect(fetch(host.url)).rejects.toThrow();
    await page.reload();
    await expect(page.getByRole('heading', { name: HEADING })).toBeVisible();
    await openSyntheticDocument(page);
    await verifyProtectedPng(page, await exportProtectedPng(page, testInfo));
  });

  test('gives a returning visitor a new publication once every page of it is closed', async ({ context }, testInfo) => {
    const folder = testInfo.outputPath('site');
    await cp(SITE_FOLDER, folder, { recursive: true });
    const host = servePagesSite(folder);
    try {
      const first = await context.newPage();
      await first.goto(host.url);
      await reloadOnceInstalled(first);
      await publishAnotherVersion(folder);

      await first.reload();
      await expect(first.getByRole('heading', { name: HEADING })).toBeVisible();
      expect(await publicationOf(first)).toBeNull();
      await first.evaluate(async () => (await navigator.serviceWorker.ready).update());
      await expect.poll(() => first.evaluate(async () => !!(await navigator.serviceWorker.ready).waiting))
        .toBe(true);
      await first.reload();
      expect(await publicationOf(first)).toBeNull();
      await first.close();

      await expect(async () => {
        const returning = await context.newPage();
        try {
          await returning.goto(host.url);
          expect(await publicationOf(returning)).toBe(NEXT_PUBLICATION);
        } finally {
          await returning.close();
        }
      }).toPass();
    } finally {
      await host.stop();
    }
  });

  test('answers both forms of its address, and no other one, before and after its installation', async ({ page }) => {
    const host = servePagesSite(SITE_FOLDER);
    const unslashed = host.url.slice(0, -1);
    const unknown = new URL('unknown/address', host.url).href;
    const visit = async () => {
      await page.goto(unslashed);
      expect(page.url()).toBe(host.url);
      await expect(page.getByRole('heading', { name: HEADING })).toBeVisible();
      expect((await page.goto(unknown))?.status()).toBe(404);
    };
    try {
      await visit();
      await page.goto(host.url);
      await reloadOnceInstalled(page);
      await visit();
    } finally {
      await host.stop();
    }
  });
});

/** The mark the page of a later publication carries, absent from the first one. */
function publicationOf(page: Page): Promise<string | null> {
  return page.locator('html').getAttribute('data-publication');
}

/** Changes the page of a built site, and its entry in the list of the service worker as a build would. */
async function publishAnotherVersion(folder: string): Promise<void> {
  const rewrite = async (name: string, pattern: string | RegExp, replacement: string) => {
    const file = join(folder, name);
    const content = await Bun.file(file).text();
    const changed = content.replace(pattern, replacement);
    expect(changed, `${name} holds what a publication changes`).not.toBe(content);
    await Bun.write(file, changed);
  };
  await rewrite('index.html', '<html', `<html data-publication="${NEXT_PUBLICATION}"`);
  await rewrite('sw.js', /(url:"index\.html",revision:")[0-9a-f]+/, `$1${NEXT_PUBLICATION}`);
}
