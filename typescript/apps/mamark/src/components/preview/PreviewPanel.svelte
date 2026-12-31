<script lang="ts">
  import Columns2 from '@lucide/svelte/icons/columns-2';
  import Eye from '@lucide/svelte/icons/eye';
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';
  import Panel from '../primitives/Panel.svelte';
  import PreviewFigure from './PreviewFigure.svelte';
  import ZoomControl from './ZoomControl.svelte';

  const INITIAL_ZOOM_PERCENT = 100;
  const VIEW = 'px-3 py-2 text-[0.85rem]';

  let {
    original = '', preview = '', loading = false, error = '', textMissing = false, kind = 'web', verifying = false,
  }: {
    original?: string;
    preview?: string;
    loading?: boolean;
    error?: string;
    /** Whether there is no text to draw. */
    textMissing?: boolean;
    kind?: 'native' | 'web';
    verifying?: boolean;
  } = $props();
  let view = $state<'before' | 'after' | 'compare'>('after');
  let zoom = $state(INITIAL_ZOOM_PERCENT);
</script>

<Panel aria-label={french.preview.region}>
  <div class="relative mb-4">
    <div>
      <h2>{verifying ? french.preview.verifyingHeading : french.preview.visibleHeading}</h2>
      <small>
        {kind === 'native' ? french.preview.nativeEngine : french.preview.webEngine} · {french.preview.localProcessing}
      </small>
    </div>
    <span class="absolute top-1/2 right-0 -translate-y-1/2 bg-panel text-[0.75rem] text-badge
        max-narrow:top-1 max-narrow:translate-y-0"
      role="status">{loading ? french.preview.updating : ''}</span>
  </div>
  {#if original}
    {#if !verifying}
      <div class="mb-4 flex flex-wrap gap-[0.45rem]" role="group" aria-label={french.preview.comparison}>
        <Button variant="toggle" class={VIEW} pressed={view === 'before'} onclick={() => view = 'before'}>
          {french.preview.before}
        </Button>
        <Button variant="toggle" class={VIEW} pressed={view === 'after'} onclick={() => view = 'after'}>
          <Eye size={15} /> {french.preview.after}
        </Button>
        <Button variant="toggle" class={VIEW} pressed={view === 'compare'} onclick={() => view = 'compare'}>
          <Columns2 size={15} /> {french.preview.compare}
        </Button>
      </div>
    {/if}
    <div class="relative">
      <div class={['overflow-hidden rounded-box bg-viewport',
          view === 'compare' && !verifying && 'grid grid-cols-2 gap-[0.65rem] max-narrow:grid-cols-1']}
        aria-busy={loading}>
        {#if verifying || view !== 'after'}
          <PreviewFigure caption={french.preview.original} source={original}
            alternative={french.preview.originalAlternative} {zoom} />
        {/if}
        {#if !verifying && view !== 'before'}
          <PreviewFigure
            caption={`${french.preview.visibleLayer} ${loading ? french.preview.visibleLayerUpdating : ''}`}
            source={preview} alternative={french.preview.previewAlternative} {zoom}
            placeholder={loading ? french.preview.rendering : textMissing ? french.preview.missingText : ''} />
        {/if}
      </div>
      {#if error}
        <p class="absolute inset-x-2 bottom-2 max-h-[calc(100%-1rem)] overflow-auto rounded-box bg-danger p-[0.8rem]
            wrap-anywhere text-danger-text"
          role="alert">{error}</p>
      {/if}
    </div>
    <ZoomControl bind:zoom />
    {#if !verifying}<p class="text-[0.8rem] leading-normal text-muted">{french.preview.fidelity}</p>{/if}
  {:else}
    <div class="grid min-h-[250px] place-items-center p-8 text-center text-muted">{french.preview.empty}</div>
  {/if}
</Panel>
