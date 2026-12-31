import type { Engine } from '../../engine/engine';
import { BrowserEngine } from './browser-engine';

/** The WebAssembly engine, run in a worker. */
export const engine: Engine = new BrowserEngine(
  () => new Worker(new URL('./worker.ts', import.meta.url), { type: 'module' }),
);
