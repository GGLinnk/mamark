import { expect, test } from 'bun:test';
import { recipientLabel } from '../../recipient/recipient-label';
import { emptyRecipient } from '../../recipient/recipient-message';

const example = () => ({ ...emptyRecipient(), recipient: 'Organisme test', purpose: 'Location' });

test('recipient mode includes every provided field without changing its spelling', () => {
  const result = recipientLabel({
    ...example(), owner: 'Élodie Test', validFrom: '2026-11-07',
    validUntil: '2026-12-07', reference: 'Dossier 42',
  });
  expect(result.error).toBe('');
  expect(result.label).toBe(
    'COPIE POUR Organisme test / USAGE : Location / TITULAIRE : Élodie Test'
      + ' / DU 2026-11-07 / AU 2026-12-07 / REF : Dossier 42',
  );
});

test('recipient and purpose are required, optional fields stay absent', () => {
  expect(recipientLabel(emptyRecipient()).label).toBe('');
  expect(recipientLabel({ ...example(), purpose: ' ' }).label).toBe('');
  expect(recipientLabel(example())).toEqual({ label: 'COPIE POUR Organisme test / USAGE : Location', error: '' });
});

test('uses calendar validation, including leap days and invalid ordering', () => {
  expect(recipientLabel({ ...example(), validFrom: '2024-02-29' }).error).toBe('');
  for (const validFrom of ['2026-02-29', '2026-04-31', '2026-13-01', '2026-1-01', '0000-01-01']) {
    expect(recipientLabel({ ...example(), validFrom }).error).not.toBe('');
  }
  expect(recipientLabel({ ...example(), validFrom: '2026-12-08', validUntil: '2026-12-07' }).label).toBe('');
  expect(recipientLabel({ ...example(), validFrom: '2026-12-07', validUntil: '2026-12-07' }).error).toBe('');
});

test('never drops information silently to fit the engine capacity', () => {
  const reference = 'R'.repeat(240);
  const result = recipientLabel({ ...example(), reference });
  expect(result.error).not.toBe('');
  expect(result.label).toContain(reference);
});
