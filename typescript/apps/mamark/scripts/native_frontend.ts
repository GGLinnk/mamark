/** One native interface bundle per validation run, built here or verified from a previous job. */
import { record } from './native_frontend/record';
import { verify } from './native_frontend/verify';

/** The manifest names the files of both language trees from here. */
const repositoryRoot = Bun.fileURLToPath(new URL('../../../../', import.meta.url));
const frontendRoot = Bun.fileURLToPath(new URL('../', import.meta.url));

if (import.meta.main) {
  if (Bun.argv[2] === 'record') {
    await record(repositoryRoot, Bun.env.GITHUB_SHA ?? '');
  } else if (Bun.env.MAMARK_PREBUILT_SHA) {
    await verify(repositoryRoot, Bun.env.MAMARK_PREBUILT_SHA);
    console.log('Using the verified native UI bundle from this build.');
  } else {
    const build = Bun.spawn(['bun', 'run', 'build:native'],
      { cwd: frontendRoot, stdout: 'inherit', stderr: 'inherit' });
    const exitCode = await build.exited;
    if (exitCode !== 0) throw new Error(`Native frontend build failed (${exitCode})`);
  }
}
