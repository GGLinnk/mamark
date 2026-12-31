import { MAX_LABEL_CHARACTERS } from '../options/limits';
import { french } from '../text/french';
import { validDate } from './calendar-date';
import type { RecipientMessage } from './recipient-message';

/**
 * The label composed from the recipient fields, or why there is none.
 *
 * @remarks
 * Nothing is shortened or left out: a label over capacity comes back whole, with its error.
 */
export function recipientLabel(fields: RecipientMessage): { label: string; error: string } {
  const recipient = fields.recipient.trim();
  const purpose = fields.purpose.trim();
  if (!recipient || !purpose) return { label: '', error: french.recipientLabel.missingFields };
  for (const date of [fields.validFrom, fields.validUntil]) {
    if (date && !validDate(date)) return { label: '', error: french.recipientLabel.invalidDate };
  }
  if (fields.validFrom && fields.validUntil && fields.validFrom > fields.validUntil) {
    return { label: '', error: french.recipientLabel.endBeforeStart };
  }
  const parts = [french.recipientLabel.recipient(recipient), french.recipientLabel.purpose(purpose)];
  if (fields.owner.trim()) parts.push(french.recipientLabel.owner(fields.owner.trim()));
  if (fields.validFrom) parts.push(french.recipientLabel.validFrom(fields.validFrom));
  if (fields.validUntil) parts.push(french.recipientLabel.validUntil(fields.validUntil));
  if (fields.reference.trim()) parts.push(french.recipientLabel.reference(fields.reference.trim()));
  const label = parts.join(french.recipientLabel.separator);
  const length = Array.from(label).length;
  return {
    label,
    error: length > MAX_LABEL_CHARACTERS ? french.recipientLabel.overCapacity(length) : '',
  };
}
