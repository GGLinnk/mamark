import type { Identity } from '../../engine/identity';
import type { EngineFailure } from '../../engine/error/engine-failure';
import type { MarkOptions } from '../../engine/mark-options';
import type { PreviewOptions } from '../../engine/preview-options';

/** One operation asked of the worker, under an identifier its response repeats. */
export type WorkerRequest =
  | { id: number; action: 'preview'; image: ArrayBuffer; options: PreviewOptions; font: ArrayBuffer }
  | { id: number; action: 'mark'; image: ArrayBuffer; options: MarkOptions; font: ArrayBuffer }
  | { id: number; action: 'verify'; image: ArrayBuffer; identity: Identity };

/** The result of one request, or what its failure reports: a cause, or only a text. */
export type WorkerResponse =
  | { id: number; ok: true; answer: unknown }
  | { id: number; ok: false; failure: EngineFailure | string };
