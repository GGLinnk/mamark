/** Runs effects outside a component, until the returned function is called. */
export function effectRoot(create: () => void): () => void {
  return $effect.root(create);
}
