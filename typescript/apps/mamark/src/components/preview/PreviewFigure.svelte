<script lang="ts">
  let { caption, source, alternative, zoom, placeholder = '' }: {
    caption: string;
    /** The image shown, or nothing while there is only the placeholder. */
    source: string;
    alternative: string;
    zoom: number;
    placeholder?: string;
  } = $props();
</script>

<figure class="min-w-0">
  <figcaption class="truncate p-[0.6rem] text-[0.8rem] text-caption">{caption}</figcaption>
  {#if source}
    <div class="max-h-[min(65dvh,720px)] overflow-auto overscroll-contain">
      <img class="h-auto max-w-none" src={source} alt={alternative} style:width={`${zoom}%`} />
    </div>
  {:else}
    <div class="grid min-h-[250px] place-items-center p-8 text-center text-muted">{placeholder}</div>
  {/if}
</figure>
