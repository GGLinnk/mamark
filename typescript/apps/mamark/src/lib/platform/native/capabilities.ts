import { TransportContractError } from '../../engine/error/transport-contract-error';
import { TRANSPORT_VERSION } from './protocol';

/** How an image request travels to the application. */
export type RequestEncoding = 'raw' | 'base64';
/** What the application declares about its transport. */
export interface Capabilities { version: typeof TRANSPORT_VERSION; requestEncoding: RequestEncoding }

/** Checks the declaration of the application. */
export function capabilities(declared: unknown): Capabilities {
  if (typeof declared !== 'object' || declared === null) throw new TransportContractError('not-an-object');
  const candidate = declared as Partial<Capabilities>;
  if (candidate.version !== TRANSPORT_VERSION) throw new TransportContractError('version');
  if (!['raw', 'base64'].includes(candidate.requestEncoding ?? '')) throw new TransportContractError('encoding');
  return { version: TRANSPORT_VERSION, requestEncoding: candidate.requestEncoding! };
}
