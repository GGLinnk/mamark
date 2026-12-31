import { engineError } from '../../engine/error/engine-error';
import { requestFrame } from './request-frame';
import { NativeSessionError } from '../../engine/error/native-session-error';
import { imageResponse } from './image-response';
import { NativeTransport, type Invoke } from './native-transport';
import { FILE_NAME_HEADER } from './protocol';
import { MAX_INPUT_BYTES } from '../../options/limits';
import type { Engine } from '../../engine/engine';
import { verificationReport } from '../../engine/verification-report';

/** The command call of Tauri, its rejections turned into interface failures. */
function typedRejections(invoke: Invoke): Invoke {
  return async <T>(...call: Parameters<Invoke>): Promise<T> => {
    try {
      return await invoke<T>(...call);
    } catch (rejection) {
      throw engineError(rejection);
    }
  };
}

/** An engine over the commands of the application, one transport carrying every image. */
export function createNativeEngine(tauriInvoke: Invoke): Engine {
  const invoke = typedRejections(tauriInvoke);
  const transport = new NativeTransport(invoke);
  return {
    kind: 'native',
    async preparePreview(image, font, maxEdge) {
      const id = await transport.send<number>('prepare_preview_native',
        new Uint8Array(requestFrame(image, { max_edge: maxEdge }, font)));
      if (!Number.isSafeInteger(id) || id <= 0) throw new NativeSessionError('invalid-identifier');
      let closed = false;
      return {
        async render(options) {
          if (closed) throw new NativeSessionError('closed');
          // Small JSON request on every platform, Android included.
          // The image stays on the native side while the settings change.
          return imageResponse(await invoke('render_preview_native', { id, options }));
        },
        async dispose() {
          if (closed) return;
          closed = true;
          await invoke('close_preview_native', { id });
        },
      };
    },
    async mark(image, options, font) {
      return imageResponse(await transport.send('mark_png_native', new Uint8Array(requestFrame(image, options, font))));
    },
    async verify(image, identity) {
      const frame = new Uint8Array(requestFrame(image, identity));
      return verificationReport(await transport.send('verify_mark_native', frame));
    },
    async save(image, name) {
      // A plain object: the headers are serialised with the message where Tauri posts it.
      const saved = await transport.send<boolean>('save_png', image, MAX_INPUT_BYTES,
        { headers: { [FILE_NAME_HEADER]: encodeURIComponent(name) } });
      return saved ? 'saved' : 'cancelled';
    },
    dispose() {},
  };
}
