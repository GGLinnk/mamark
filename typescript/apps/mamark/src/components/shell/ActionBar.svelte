<script lang="ts">
  import { onShortcut, SHORTCUTS } from '../../lib/shortcuts/keyboard-shortcut';
  import type { Mode } from '../../lib/state/document-session.svelte';
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';

  let { mode, busy, ready, run }: { mode: Mode; busy: boolean; ready: boolean; run: () => void } = $props();
</script>

<svelte:window onkeydown={onShortcut('process', () => run())} />

<div class="flex flex-wrap items-center justify-between gap-4 pt-5 pb-2">
  <span class="text-[0.85rem] text-muted">{busy ? french.actions.processing : french.actions.privacy}</span>
  <Button variant="primary" class="max-wide:w-full" disabled={!ready} onclick={run}
    title={french.shortcuts.process} aria-keyshortcuts={SHORTCUTS.process.announced}>
    {mode === 'mark' ? french.actions.generate : french.actions.verify}
  </Button>
</div>
