<script lang="ts">
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';

  let { name, select }: {
    name: string;
    /** Takes a font, or none, and says whether it was accepted. */
    select: (file: File | undefined) => boolean;
  } = $props();
  let picker = $state<HTMLInputElement>();
  /** The file the field named when its dialog was opened. */
  let named: File | undefined;

  /** Empties the field, so that the file chosen before is a change again. */
  function open(event: Event & { currentTarget: HTMLInputElement }): void {
    named = event.currentTarget.files?.[0];
    event.currentTarget.value = '';
  }

  /** Puts the name back into the field, its font being still in use. */
  function cancel(event: Event & { currentTarget: HTMLInputElement }): void {
    if (!named) return;
    const transfer = new DataTransfer();
    transfer.items.add(named);
    event.currentTarget.files = transfer.files;
  }

  function choose(event: Event & { currentTarget: HTMLInputElement }): void {
    // The field never names a font that was refused.
    if (!select(event.currentTarget.files?.[0])) event.currentTarget.value = '';
  }

  function remove(): void {
    if (picker) picker.value = '';
    select(undefined);
  }
</script>

<label class="field-caption block" for="font-picker">{french.settings.font}</label>
<input bind:this={picker} id="font-picker" type="file" accept=".ttf,.otf"
  onclick={open} oncancel={cancel} onchange={choose} />
<!-- The room of the chosen font, empty while none is. -->
<div class="flex h-11 items-center justify-between gap-2">
  {#if name}
    <small class="min-w-0 truncate" title={name}>{name}</small>
    <Button variant="text" class="shrink-0" onclick={remove}>{french.settings.removeFont}</Button>
  {/if}
</div>
