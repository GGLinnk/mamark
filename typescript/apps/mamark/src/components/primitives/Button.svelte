<script lang="ts">
  import type { Snippet } from 'svelte';
  import type { HTMLButtonAttributes } from 'svelte/elements';

  const ACTION = 'inline-flex min-h-11 items-center justify-center gap-[0.6rem] rounded-control border';
  const VARIANTS = {
    primary: `${ACTION} border-accent bg-accent px-4 py-3 font-semibold text-accent-text`,
    toggle: `${ACTION} border-control-line bg-control aria-pressed:border-active-line aria-pressed:bg-active
      aria-pressed:text-active-text`,
    text: 'min-h-11 text-link',
    icon: 'inline-flex size-11 shrink-0 items-center justify-center rounded-field bg-icon-button',
  };

  let { variant, pressed, class: classes, children, ...attributes }: HTMLButtonAttributes & {
    variant: keyof typeof VARIANTS;
    /** Makes the button a toggle, and says which way it is set. */
    pressed?: boolean;
    children: Snippet;
  } = $props();
</script>

<button type="button" class={[VARIANTS[variant], classes]} aria-pressed={pressed} {...attributes}>
  {@render children()}
</button>
