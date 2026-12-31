/** The main actions that have a keyboard shortcut. */
export type ShortcutAction = 'choose-image' | 'process' | 'save';

interface Shortcut {
  /** The value of `aria-keyshortcuts` on the control of the action. */
  readonly announced: string;
  matches(event: KeyboardEvent): boolean;
  /** Whether the combination types a character, and so belongs to a text field that has the focus. */
  readonly types: boolean;
}

/** Control on most systems, Command on macOS, with no other modifier than the one asked for. */
function commandEnter(event: KeyboardEvent, shift: boolean): boolean {
  return event.key === 'Enter' && (event.ctrlKey || event.metaKey) && !event.altKey && event.shiftKey === shift;
}

/**
 * Whether the event is that of a letter, on the layout in use.
 *
 * @remarks
 * A modifier that types another character, as Option does on macOS, leaves the key at its usual place.
 * With bépo or Dvorak on macOS, that usual key answers, as the event gives no layout.
 */
function letter(event: KeyboardEvent, wanted: string): boolean {
  return /^[a-z]$/i.test(event.key) ? event.key.toUpperCase() === wanted : event.code === `Key${wanted}`;
}

/** The combination of each action. */
export const SHORTCUTS: Record<ShortcutAction, Shortcut> = {
  'choose-image': {
    announced: 'Alt+Shift+O',
    matches: event => event.altKey && event.shiftKey && !event.ctrlKey && !event.metaKey && letter(event, 'O'),
    types: true,
  },
  process: { announced: 'Control+Enter Meta+Enter', matches: event => commandEnter(event, false), types: false },
  save: {
    announced: 'Control+Shift+Enter Meta+Shift+Enter',
    matches: event => commandEnter(event, true),
    types: false,
  },
};

const TEXT_ENTRY = 'textarea, select, [contenteditable], input:not([type="checkbox"], [type="range"], [type="file"])';

function inside(target: EventTarget | null, selector: string): boolean {
  return !!target && 'closest' in target && !!(target as Element).closest(selector);
}

/**
 * A key handler that runs an action on its shortcut.
 *
 * @remarks
 * A held key, an input composition and an event already handled are left alone.
 * A focused link keeps its own combinations, and a text field keeps those that type a character.
 */
export function onShortcut(action: ShortcutAction, run: () => void): (event: KeyboardEvent) => void {
  const shortcut = SHORTCUTS[action];
  return event => {
    if (event.repeat || event.isComposing || event.defaultPrevented || !shortcut.matches(event)) return;
    if (inside(event.target, 'a[href]') || (shortcut.types && inside(event.target, TEXT_ENTRY))) return;
    event.preventDefault();
    run();
  };
}
