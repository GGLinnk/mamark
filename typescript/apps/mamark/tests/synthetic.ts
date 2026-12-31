/** The library-encoded synthetic image the native and web acceptance suites share. */
export async function syntheticPng(): Promise<Uint8Array> {
  const fixture = new URL('../../../../tests/fixtures/synthetic.png', import.meta.url);
  return new Uint8Array(await Bun.file(fixture).arrayBuffer());
}
