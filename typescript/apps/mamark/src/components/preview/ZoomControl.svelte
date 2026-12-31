<script lang="ts">
  import ZoomIn from '@lucide/svelte/icons/zoom-in';
  import { french } from '../../lib/text/french';

  const ZOOM_PERCENT = { minimum: 50, maximum: 300, step: 25 } as const;

  let { zoom = $bindable() }: { zoom: number } = $props();
</script>

<label class="mt-[0.7rem] flex items-center gap-[0.7rem] text-[0.8rem]" for="preview-zoom">
  <ZoomIn size={16} /> {french.preview.zoom}
  <input id="preview-zoom" class="min-w-10 flex-1" type="range" min={ZOOM_PERCENT.minimum} max={ZOOM_PERCENT.maximum}
    step={ZOOM_PERCENT.step} bind:value={zoom} />
  <output class="min-w-[3.2rem]">{zoom} %</output>
</label>
