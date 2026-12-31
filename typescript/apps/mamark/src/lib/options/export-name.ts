const MAXIMUM_STEM_CHARACTERS = 100;

/** The file name of an export, built from the source name without separators. */
export function exportName(original: string): string {
  const allowed = original.replace(/\.[^.]+$/, '').replace(/[^\p{L}\p{N}._-]/gu, '_');
  // By code points: a cut inside a pair of UTF-16 units leaves a name that cannot be encoded.
  const stem = Array.from(allowed).slice(0, MAXIMUM_STEM_CHARACTERS).join('');
  return `mamark-${stem || 'protected'}.png`;
}
