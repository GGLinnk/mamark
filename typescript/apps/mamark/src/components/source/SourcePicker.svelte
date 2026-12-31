<script lang="ts">
  import CloudUpload from '@lucide/svelte/icons/cloud-upload';
  import FileImage from '@lucide/svelte/icons/file-image';
  import { onShortcut, SHORTCUTS } from '../../lib/shortcuts/keyboard-shortcut';
  import { ACCEPTED_IMAGE_TYPES } from '../../lib/options/limits';
  import { french } from '../../lib/text/french';
  import Panel from '../primitives/Panel.svelte';

  let { name = '', disabled = false, select }: {
    name?: string;
    disabled?: boolean;
    select: (file: File | undefined) => void;
  } = $props();
  let dragging = $state(false);
  let picker = $state<HTMLInputElement>();

  function drop(event: DragEvent): void {
    event.preventDefault();
    dragging = false;
    if (!disabled) select(event.dataTransfer?.files[0]);
  }
</script>

<svelte:window onkeydown={onShortcut('choose-image', () => picker?.click())} />

<Panel class="flex flex-wrap items-center justify-between gap-4 data-dragging:border-drop-line data-dragging:bg-drop"
  data-dragging={dragging || undefined} role="presentation"
  ondragover={event => { event.preventDefault(); dragging = !disabled; }}
  ondragleave={() => dragging = false} ondrop={drop}>
  <div class="flex min-w-0 items-center gap-[0.8rem]">
    {#if name}
      <FileImage size={24} />
      <div><strong class="block wrap-anywhere">{name}</strong><small>{french.source.originalKept}</small></div>
    {:else}
      <CloudUpload size={24} />
      <div>
        <strong class="block wrap-anywhere">{french.source.importTitle}</strong>
        <small>{french.source.importHint}</small>
      </div>
    {/if}
  </div>
  <input bind:this={picker} id="image-picker" class="peer sr-only" type="file"
    accept={ACCEPTED_IMAGE_TYPES.join(',')}
    aria-keyshortcuts={SHORTCUTS['choose-image'].announced} {disabled}
    onchange={event => { select(event.currentTarget.files?.[0]); event.currentTarget.value = ''; }} />
  <label class="inline-flex min-h-11 cursor-pointer items-center justify-center gap-[0.6rem] rounded-control border
      border-button-line bg-secondary px-4 py-3 font-semibold data-disabled:cursor-not-allowed
      data-disabled:opacity-50 peer-focus-visible:outline-3 peer-focus-visible:outline-offset-3
      peer-focus-visible:outline-focus"
    data-disabled={disabled || undefined} for="image-picker" title={french.shortcuts.chooseImage}>
    {name ? french.source.change : french.source.choose}
  </label>
</Panel>
