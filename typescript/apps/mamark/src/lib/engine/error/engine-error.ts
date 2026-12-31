import { engineFailure } from './engine-failure';
import { EngineFaultError } from './engine-fault-error';
import { EngineRefusalError } from './engine-refusal-error';
import type { MamarkError } from './mamark-error';

/** The interface failure of a rejection that comes from the engine or its platform. */
export function engineError(rejection: unknown): MamarkError {
  const failure = engineFailure(rejection);
  return failure ? new EngineRefusalError(failure) : new EngineFaultError(String(rejection));
}
