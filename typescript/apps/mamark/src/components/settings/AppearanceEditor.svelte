<script lang="ts">
  import type { Appearance } from '../../lib/engine/appearance';
  import { defaultAppearance, freshSeed } from '../../lib/options/default-options';
  import { APPEARANCE } from '../../lib/options/limits';
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';
  import CheckboxField from '../primitives/CheckboxField.svelte';
  import RangeField from '../primitives/RangeField.svelte';

  const ANGLE_STEP = 1;
  const RATIO_STEP = 0.01;

  /** The sliders of the advanced settings, in the order shown. */
  const VARIATIONS = [
    { id: 'mark-angle', setting: 'angle', step: ANGLE_STEP, label: french.appearance.angle },
    { id: 'angle-jitter', setting: 'angle_jitter', step: ANGLE_STEP, label: french.appearance.angleJitter },
    { id: 'spacing-jitter', setting: 'spacing_jitter', step: RATIO_STEP, label: french.appearance.spacingJitter },
    { id: 'size-jitter', setting: 'size_jitter', step: RATIO_STEP, label: french.appearance.sizeJitter },
    { id: 'wave-amplitude', setting: 'wave', step: RATIO_STEP, label: french.appearance.wave },
    { id: 'color-jitter', setting: 'color_jitter', step: RATIO_STEP, label: french.appearance.colorJitter },
    { id: 'opacity-jitter', setting: 'opacity_jitter', step: RATIO_STEP, label: french.appearance.opacityJitter },
  ] as const;

  let { appearance = $bindable() }: { appearance: Appearance | undefined } = $props();

  function regenerate(): void {
    if (appearance) appearance = { ...appearance, seed: freshSeed() };
  }
</script>

<CheckboxField label={french.appearance.variable} checked={!!appearance}
  onchange={checked => appearance = checked ? defaultAppearance() : undefined} />
<small class="mt-2">{french.appearance.reproducible}</small>
{#if appearance}
  <Button variant="text" onclick={regenerate}>{french.appearance.regenerate}</Button>
  <details class="mt-2">
    <summary class="flex min-h-11 cursor-pointer items-center text-[0.9rem]">{french.appearance.advanced}</summary>
    {#each VARIATIONS as { id, setting, step, label } (id)}
      <RangeField {id} label={label(appearance[setting])} {step} bind:value={appearance[setting]}
        minimum={APPEARANCE[setting].minimum} maximum={APPEARANCE[setting].maximum} />
    {/each}
    <CheckboxField label={french.appearance.varyWeight} bind:checked={appearance.vary_weight} />
    <CheckboxField label={french.appearance.varySlant} bind:checked={appearance.vary_slant} />
    <small class="mt-2">{french.appearance.notGuaranteed}</small>
  </details>
{/if}
