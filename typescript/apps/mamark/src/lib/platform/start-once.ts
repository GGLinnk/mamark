/**
 * Runs a start once and keeps what it gave.
 *
 * @remarks
 * A failed start is forgotten, so that the next call tries again.
 */
export function startOnce<T>(start: () => Promise<T>): () => Promise<T> {
  let started: Promise<T> | undefined;
  return () => started ??= start().catch(cause => {
    started = undefined;
    throw cause;
  });
}
