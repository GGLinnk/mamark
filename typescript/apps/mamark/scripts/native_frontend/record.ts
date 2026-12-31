import {
  assetPaths, COMMIT_PATTERN, ENTRY_ASSET, hashFile, MANIFEST_FILE, MANIFEST_VERSION, safeAsset,
  type Asset, type Manifest,
} from './asset_manifest';

/** Writes the manifest of the bundle built from a commit. */
export async function record(root: string, commit: string): Promise<void> {
  if (!COMMIT_PATTERN.test(commit)) throw new Error('A complete source commit is required');
  const assets: Asset[] = [];
  for await (const path of assetPaths(root)) {
    if (!safeAsset(path)) throw new Error('Unexpected native frontend asset path');
    assets.push({ path, sha256: await hashFile(`${root}/${path}`) });
  }
  if (!assets.some(asset => asset.path === ENTRY_ASSET) || !assets.some(asset => asset.path.endsWith('/icon.ico'))) {
    throw new Error('Native frontend or platform icons are missing');
  }
  assets.sort((a, b) => a.path.localeCompare(b.path));
  const manifest: Manifest = { version: MANIFEST_VERSION, commit, assets };
  await Bun.write(`${root}/${MANIFEST_FILE}`, JSON.stringify(manifest));
}
