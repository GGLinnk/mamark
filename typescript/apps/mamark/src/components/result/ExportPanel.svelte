<script lang="ts">
  import Download from '@lucide/svelte/icons/download';
  import { onShortcut, SHORTCUTS } from '../../lib/shortcuts/keyboard-shortcut';
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';
  import Panel from '../primitives/Panel.svelte';

  let { url, save }: { url: string; save: () => void } = $props();
</script>

<svelte:window onkeydown={onShortcut('save', () => save())} />

<Panel>
  <div class="mb-4 flex flex-wrap items-center justify-between gap-[0.8rem]">
    <h2>{french.result.exportHeading}</h2>
    <Button variant="primary" onclick={save} title={french.shortcuts.save}
      aria-keyshortcuts={SHORTCUTS.save.announced}>
      <Download size={17} /> {french.result.save}
    </Button>
  </div>
  <img class="m-auto block max-h-[500px] max-w-full" src={url} alt={french.result.exportAlternative} />
</Panel>
