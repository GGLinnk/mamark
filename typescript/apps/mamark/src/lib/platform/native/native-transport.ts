import { base64 } from '@scure/base';
import type { InvokeArgs, InvokeOptions } from '@tauri-apps/api/core';
import { RequestTooLargeError } from '../../engine/error/request-too-large-error';
import { startOnce } from '../start-once';
import { capabilities, type Capabilities, type RequestEncoding } from './capabilities';
import { TRANSPORT_VERSION } from './protocol';
import { MAX_FRAME_BYTES } from './request-frame';

/** The command call of Tauri. */
export type Invoke = <T>(command: string, args?: InvokeArgs, options?: InvokeOptions) => Promise<T>;

/** The argument of a command in the encoding asked for, refused past the limit. */
export function encodeRequest(bytes: Uint8Array, encoding: RequestEncoding, limit = MAX_FRAME_BYTES): InvokeArgs {
  if (bytes.byteLength > limit) throw new RequestTooLargeError('frame', bytes.byteLength, limit);
  return encoding === 'raw' ? bytes : { version: TRANSPORT_VERSION, encoding: 'base64', data: base64.encode(bytes) };
}

/**
 * Sends image commands in the request encoding the application declares.
 *
 * @remarks
 * Android takes JSON with Base64, so the encoding is asked for, never guessed from the user agent.
 */
export class NativeTransport {
  private readonly negotiate: () => Promise<Capabilities>;

  constructor(private readonly invoke: Invoke) {
    this.negotiate = startOnce(() => invoke<unknown>('native_transport').then(capabilities));
  }

  /** Negotiates once, then invokes the command once. */
  async send<T>(
    command: string, bytes: Uint8Array, limit = MAX_FRAME_BYTES, options?: InvokeOptions,
  ): Promise<T> {
    if (bytes.byteLength > limit) throw new RequestTooLargeError('frame', bytes.byteLength, limit);
    const transport = await this.negotiate();
    // Each operation is invoked once; a failing save must never be retried implicitly.
    return this.invoke<T>(command, encodeRequest(bytes, transport.requestEncoding, limit), options);
  }
}
