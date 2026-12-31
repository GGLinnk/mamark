/**
 * The fields of the recipient mode.
 *
 * @remarks
 * Only the label composed from them reaches the engine.
 * No field can be read back from the invisible mark.
 */
export interface RecipientMessage {
  recipient: string;
  owner: string;
  purpose: string;
  validFrom: string;
  validUntil: string;
  reference: string;
}

/** A form with every field blank. */
export function emptyRecipient(): RecipientMessage {
  return { recipient: '', owner: '', purpose: '', validFrom: '', validUntil: '', reference: '' };
}
