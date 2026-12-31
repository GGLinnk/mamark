import { invoke } from '@tauri-apps/api/core';
import { createNativeEngine } from './native-engine';

/** The engine of the Tauri application. */
export const engine = createNativeEngine(invoke);
