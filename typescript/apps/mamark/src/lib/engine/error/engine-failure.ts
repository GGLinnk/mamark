/** A failure as the engine or the application reports it. */
export interface EngineFailure {
  /** Number of the cause, one of `ERROR_CODES` unless the engine is newer than the interface. */
  code: number;
  /** Name of the cause. */
  name: string;
  /** What happened, in English. */
  message: string;
}

/** The reported failure a rejection holds, when it holds one. */
export function engineFailure(rejection: unknown): EngineFailure | undefined {
  // A DOMException has a numeric code too, which numbers something else.
  if (typeof rejection !== 'object' || rejection === null || rejection instanceof Error) return undefined;
  const { code, name, message } = rejection as Partial<EngineFailure>;
  return Number.isInteger(code) && typeof name === 'string' && typeof message === 'string'
    ? { code: code!, name, message } : undefined;
}
