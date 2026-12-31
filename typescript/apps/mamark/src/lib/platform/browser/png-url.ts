/** An object URL over a private copy of the PNG bytes, revoked by the caller. */
export function pngUrl(bytes: Uint8Array): string {
  const copy = new Uint8Array(bytes.byteLength);
  copy.set(bytes);
  return URL.createObjectURL(new Blob([copy.buffer], { type: 'image/png' }));
}
