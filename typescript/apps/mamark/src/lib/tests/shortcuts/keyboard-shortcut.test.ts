import { expect, test } from 'bun:test';
import { onShortcut, type ShortcutAction } from '../../shortcuts/keyboard-shortcut';

/** Stands for a focused element: it matches a selector when one of its tags is named there. */
function focused(tag: string): EventTarget {
  const closest = (selector: string) => selector.split(/[\s,()\[\]]+/).includes(tag) ? {} : null;
  return { closest } as unknown as EventTarget;
}

function press(action: ShortcutAction, keys: Partial<KeyboardEvent>): { ran: boolean; prevented: boolean } {
  let ran = false;
  let prevented = false;
  onShortcut(action, () => { ran = true; })({
    key: '', code: '', ctrlKey: false, metaKey: false, altKey: false, shiftKey: false, repeat: false,
    isComposing: false, defaultPrevented: false, target: null, preventDefault: () => { prevented = true; }, ...keys,
  } as KeyboardEvent);
  return { ran, prevented };
}

const enter = { key: 'Enter' };
const choose = { key: 'O', code: 'KeyO', altKey: true, shiftKey: true };

test('each action answers its own combination, with Control or Command', () => {
  for (const modifier of [{ ctrlKey: true }, { metaKey: true }]) {
    expect(press('process', { ...enter, ...modifier })).toEqual({ ran: true, prevented: true });
    expect(press('save', { ...enter, ...modifier, shiftKey: true }).ran).toBe(true);
    expect(press('process', { ...enter, ...modifier, shiftKey: true }).ran).toBe(false);
    expect(press('save', { ...enter, ...modifier }).ran).toBe(false);
  }
  expect(press('choose-image', choose).ran).toBe(true);
});

test('typing is left alone', () => {
  expect(press('process', enter)).toEqual({ ran: false, prevented: false });
  expect(press('process', { ...enter, ctrlKey: true, altKey: true }).ran).toBe(false);
  expect(press('choose-image', { ...choose, ctrlKey: true }).ran).toBe(false);
  expect(press('choose-image', { ...choose, target: focused('textarea') })).toEqual({ ran: false, prevented: false });
  expect(press('process', { ...enter, ctrlKey: true, target: focused('textarea') }).ran).toBe(true);
});

test('a held key, a composition, a handled event and a focused link are left alone', () => {
  const run = { ...enter, ctrlKey: true };
  const events = [{ repeat: true }, { isComposing: true }, { defaultPrevented: true }, { target: focused('a') }];
  for (const ignored of events) {
    expect(press('process', { ...run, ...ignored })).toEqual({ ran: false, prevented: false });
  }
});

test('the image shortcut follows the letter O, wherever the layout puts it', () => {
  const combination = { altKey: true, shiftKey: true };
  // Bépo: O sits on the key that types R elsewhere, and the key of O types L.
  expect(press('choose-image', { ...combination, key: 'O', code: 'KeyR' }).ran).toBe(true);
  expect(press('choose-image', { ...combination, key: 'L', code: 'KeyO' }).ran).toBe(false);
  // AZERTY keeps O in place; macOS types another character with Option, so the key itself counts.
  expect(press('choose-image', { ...combination, key: 'O', code: 'KeyO' }).ran).toBe(true);
  expect(press('choose-image', { ...combination, key: 'Ø', code: 'KeyO' }).ran).toBe(true);
});
