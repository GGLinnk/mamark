import {
  assetPaths, COMMIT_PATTERN, ENTRY_ASSET, hashFile, ICON_DIRECTORY, MANIFEST_FILE, MANIFEST_VERSION, safeAsset,
  SHA256_PATTERN, type Manifest,
} from './asset_manifest';

const ICON_ASSET = `${ICON_DIRECTORY}/icon.ico`;

/** Refuses a bundle that is not exactly the one recorded for the commit. */
export async function verify(root: string, commit: string): Promise<void> {
  const manifest = await Bun.file(`${root}/${MANIFEST_FILE}`).json() as Manifest;
  if (!COMMIT_PATTERN.test(commit) || manifest.version !== MANIFEST_VERSION || manifest.commit !== commit
    || !Array.isArray(manifest.assets)) {
    throw new Error('Native frontend belongs to another commit or has no valid manifest');
  }
  const names = new Set<string>();
  for (const asset of manifest.assets) {
    if (typeof asset.path !== 'string' || !safeAsset(asset.path) || names.has(asset.path)
      || !SHA256_PATTERN.test(asset.sha256)) throw new Error('Invalid native asset manifest');
    names.add(asset.path);
    if (await hashFile(`${root}/${asset.path}`) !== asset.sha256) {
      throw new Error(`Native asset changed: ${asset.path}`);
    }
  }
  if (!names.has(ENTRY_ASSET) || !names.has(ICON_ASSET)) throw new Error('Incomplete native bundle');
  // Reject additional files too: the downloaded artifact must be exactly the one verified.
  for await (const path of assetPaths(root)) {
    if (!names.has(path)) throw new Error('Unexpected extra native asset');
  }
}
