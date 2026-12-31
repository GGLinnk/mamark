const GENERATED_KEY_BYTES = 32;
const HEXADECIMAL_RADIX = 16;
const HEXADECIMAL_DIGITS_PER_BYTE = 2;

/** A random 256-bit key, in hexadecimal. */
export function freshKey(): string {
  const bytes = crypto.getRandomValues(new Uint8Array(GENERATED_KEY_BYTES));
  return Array.from(
    bytes, byte => byte.toString(HEXADECIMAL_RADIX).padStart(HEXADECIMAL_DIGITS_PER_BYTE, '0'),
  ).join('');
}
