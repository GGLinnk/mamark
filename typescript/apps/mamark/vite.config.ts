import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { VitePWA } from 'vite-plugin-pwa';

const BYTES_PER_MEBIBYTE = 1024 * 1024;
/** Largest file of the site kept for the offline start; the engine's module is below it. */
const MAX_PRECACHED_FILE_BYTES = 8 * BYTES_PER_MEBIBYTE;
const DEV_SERVER_PORT = 1420;

export default defineConfig(({ mode }) => ({
  base: './',
  plugins: [
    tailwindcss(),
    svelte(),
    VitePWA({
      disable: mode === 'native',
      injectRegister: false,
      registerType: 'prompt',
      manifest: {
        name: 'Mamark', short_name: 'Mamark', lang: 'fr',
        description: 'Filigranes locaux pour les copies de documents sensibles',
        start_url: './', scope: './', display: 'standalone',
        background_color: '#0b1019', theme_color: '#0b1019',
        icons: [{ src: 'icon.svg', sizes: 'any', type: 'image/svg+xml', purpose: 'any maskable' }],
      },
      workbox: {
        globPatterns: ['**/*.{html,js,css,wasm,svg,png,webmanifest}'],
        maximumFileSizeToCacheInBytes: MAX_PRECACHED_FILE_BYTES,
        cleanupOutdatedCaches: true, clientsClaim: true, skipWaiting: false,
        // The site has no routes: an address it has no copy of is left to the server that hosts it.
        navigateFallback: null,
        // Never cache documents, blobs, keys or requests outside the static app.
        runtimeCaching: [],
      },
    }),
  ],
  resolve: {
    alias: {
      '@engine': Bun.fileURLToPath(new URL(
        `./src/lib/platform/${mode === 'native' ? 'native' : 'browser'}/index.ts`, import.meta.url,
      )),
    },
  },
  server: {
    host: Bun.env.TAURI_DEV_HOST || '127.0.0.1', port: DEV_SERVER_PORT, strictPort: true,
    // The server can listen on a network address, so it gives the page, its sources and the packages only.
    fs: {
      allow: ['index.html', 'src', '../../../node_modules/.bun'],
      // A list of its own replaces the one of Vite, whose first four entries are repeated here.
      deny: ['.env', '.env.*', '*.{crt,pem}', '**/.git/**', '*.{keystore,jks,p12,pfx,key}'],
    },
  },
  worker: { format: 'es' },
  build: { target: ['es2022', 'chrome105', 'firefox115', 'safari16'] },
  clearScreen: false,
}));
