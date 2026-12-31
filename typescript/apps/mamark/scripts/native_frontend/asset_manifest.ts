/** The files of one native interface bundle, with the commit they were built from. */
export interface Manifest { version: typeof MANIFEST_VERSION; commit: string; assets: Asset[] }

/** One bundled file, by its path from the root of the repository. */
export interface Asset { path: string; sha256: string }

/** Format of the manifest. */
export const MANIFEST_VERSION = 1;
/** The interface, from the root of the repository. */
export const FRONTEND_DIRECTORY = 'typescript/apps/mamark';
/** The icons of the native application, from the root of the repository. */
export const ICON_DIRECTORY = 'rust/apps/mamark-app/icons';
/** The manifest, from the root of the repository. */
export const MANIFEST_FILE = `${FRONTEND_DIRECTORY}/native-assets.json`;
/** The folders a native bundle is made of. */
export const ASSET_DIRECTORIES = [`${FRONTEND_DIRECTORY}/dist`, ICON_DIRECTORY] as const;
/** The page every bundle holds. */
export const ENTRY_ASSET = `${FRONTEND_DIRECTORY}/dist/index.html`;
/** A complete commit identifier. */
export const COMMIT_PATTERN = /^[0-9a-f]{40}$/;
/** A file digest in hexadecimal. */
export const SHA256_PATTERN = /^[0-9a-f]{64}$/;

/** Whether a manifest path stays inside the bundled folders. */
export function safeAsset(path: string): boolean {
  return ASSET_DIRECTORIES.some(directory => path.startsWith(`${directory}/`))
    && /^[A-Za-z0-9._@+\/-]+$/.test(path)
    && !path.split('/').some(part => part === '.' || part === '..' || !part);
}

/** The SHA-256 digest of a file. */
export async function hashFile(path: string): Promise<string> {
  return new Bun.CryptoHasher('sha256').update(await Bun.file(path).arrayBuffer()).digest('hex');
}

/** The paths of the files present in the bundled folders. */
export async function* assetPaths(root: string): AsyncGenerator<string> {
  for (const directory of ASSET_DIRECTORIES) {
    const files = new Bun.Glob('**/*').scan({ cwd: `${root}/${directory}`, onlyFiles: true, followSymlinks: false });
    for await (const name of files) yield `${directory}/${name.replaceAll('\\', '/')}`;
  }
}
