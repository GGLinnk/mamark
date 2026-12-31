<script lang="ts">
  import ScanSearch from '@lucide/svelte/icons/scan-search';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import type { Mode } from '../../lib/state/document-session.svelte';
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';

  const TAB = 'px-4 py-[0.7rem] max-narrow:flex-1 max-narrow:p-[0.65rem] max-narrow:text-[0.8rem]';

  let { mode = $bindable(), disabled = false }: { mode: Mode; disabled?: boolean } = $props();
</script>

<nav class="my-6 flex flex-wrap gap-2" aria-label={french.modes.navigation}>
  <Button variant="toggle" class={TAB} pressed={mode === 'mark'} {disabled} onclick={() => mode = 'mark'}>
    <ShieldCheck size={17} /> {french.modes.mark}
  </Button>
  <Button variant="toggle" class={TAB} pressed={mode === 'verify'} {disabled} onclick={() => mode = 'verify'}>
    <ScanSearch size={17} /> {french.modes.verify}
  </Button>
</nav>
