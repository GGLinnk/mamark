import { plugin } from 'bun';
import { compileModule } from 'svelte/compiler';

/** Compiles the runes of the modules under test, as the Vite plugin does for the application. */
plugin({
  name: 'svelte-runes',
  setup(build) {
    build.onLoad({ filter: /\.svelte\.ts$/ }, async ({ path }) => {
      const javascript = new Bun.Transpiler({ loader: 'ts' }).transformSync(await Bun.file(path).text());
      return { contents: compileModule(javascript, { filename: path }).js.code, loader: 'js' };
    });
  },
});
