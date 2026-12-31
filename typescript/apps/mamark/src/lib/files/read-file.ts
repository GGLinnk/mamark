import { FileReadError } from '../engine/error/file-read-error';

/** The bytes of a chosen file, or the failure that names which file can no longer be read. */
export async function readFile(file: Blob, part: FileReadError['part']): Promise<ArrayBuffer> {
  try {
    return await file.arrayBuffer();
  } catch (cause) {
    throw new FileReadError(part, cause);
  }
}
