/**
 * The pixels of a displayed image, encoded again as PNG.
 *
 * @remarks
 * Standard image and canvas APIs are used, so the content security policy stays as delivered.
 * A round trip of the pixels says nothing about the bytes of the saved file.
 * The function is self-contained, for Playwright to run it in the WebView.
 */
export async function renderedPng(image: HTMLImageElement): Promise<number[]> {
  await image.decode();
  const canvas = document.createElement('canvas');
  canvas.width = image.naturalWidth;
  canvas.height = image.naturalHeight;
  if (!canvas.width || !canvas.height) throw new Error('Export image has no decoded pixels');
  const context = canvas.getContext('2d');
  if (!context) throw new Error('Canvas read-back unavailable');
  context.drawImage(image, 0, 0);
  const blob = await new Promise<Blob>((resolve, reject) => {
    canvas.toBlob(png => png ? resolve(png) : reject(new Error('PNG read-back failed')), 'image/png');
  });
  return Array.from(new Uint8Array(await blob.arrayBuffer()));
}
