<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLAttributes } from 'svelte/elements';

  let { element = 'section', class: classes, children, ...attributes }: HTMLAttributes<HTMLElement> & {
    element?: 'section' | 'aside';
    children: Snippet;
  } = $props();
</script>

<svelte:element this={element}
  class={['min-w-0 rounded-panel border border-panel-line bg-panel p-5 max-narrow:p-[0.85rem]', classes]}
  {...attributes}>
  {@render children()}
</svelte:element>
