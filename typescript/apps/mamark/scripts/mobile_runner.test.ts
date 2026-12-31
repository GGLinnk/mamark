import { expect, test } from 'bun:test';
import { chmod, rm } from 'node:fs/promises';

/** The repository, whose two package manifests carry the mobile commands. */
const REPOSITORY = new URL('../../../../', import.meta.url);
/** The files that decide what a script run from a folder of the repository is told. */
const SETTINGS = [
  'package.json', 'bunfig.toml', 'typescript/apps/mamark/package.json', 'typescript/apps/mamark/bunfig.toml',
];
const WINDOWS = process.platform === 'win32';
/**
 * A `tauri` command that prints what it is told, in place of the real one.
 *
 * @remarks
 * A script of the system, as the CLI reads the variables of its process: a script run by Bun can see other values.
 */
const STAND_IN = WINDOWS
  ? '@echo off\r\necho runner=%npm_execpath%\r\necho arguments=%*\r\n'
  : '#!/bin/sh\necho "runner=$npm_execpath"\necho "arguments=$*"\n';
/** Longest the two commands may take, on a busy machine. */
const PATIENCE_MS = 60_000;

/**
 * The variables of this process, without what a run by Bun hands down, with a folder first on the path.
 *
 * @remarks
 * `npm_` variables, `NODE` and the Node stand-in of Bun on the path can give the path of Bun by themselves.
 */
function variables(folder: string): Record<string, string | undefined> {
  const separator = WINDOWS ? ';' : ':';
  return Object.fromEntries(Object.entries(process.env)
    .filter(([name]) => !name.startsWith('npm_') && name !== 'NODE')
    .map(([name, value]) => [name, name.toUpperCase() === 'PATH'
      ? [folder, ...value!.split(separator).filter(entry => !entry.includes('bun-node-'))].join(separator)
      : value]));
}

test('a mobile command started from another folder tells the Tauri CLI that Bun runs it', async () => {
  const copy = `${Bun.env.RUNNER_TEMP || Bun.env.TMPDIR || Bun.env.TEMP || '/tmp'}/mamark-mobile-${crypto.randomUUID()}`;
  for (const name of SETTINGS) await Bun.write(`${copy}/${name}`, await Bun.file(new URL(name, REPOSITORY)).text());
  // Bun finds the root manifest from this folder, and reads no setting file there.
  await Bun.write(`${copy}/rust/present`, '');
  const standIn = `${copy}/stand-in/${WINDOWS ? 'tauri.cmd' : 'tauri'}`;
  await Bun.write(standIn, STAND_IN);
  await chmod(standIn, 0o755);
  try {
    for (const platform of ['android', 'ios']) {
      const run = Bun.spawnSync([process.execPath, 'run', `${platform}:init`], {
        cwd: `${copy}/rust`, env: variables(`${copy}/stand-in`),
      });
      const printed = run.stdout.toString().split(/\r?\n/);
      expect(printed).toContain(`arguments=${platform} init --ci`);
      // `tauri init` writes this name into the project it generates, and stops on an empty one.
      expect(printed).toContain('runner=bun');
    }
  } finally {
    await rm(copy, { recursive: true, force: true });
  }
}, PATIENCE_MS);
