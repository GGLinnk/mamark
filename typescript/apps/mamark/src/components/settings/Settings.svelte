<script lang="ts">
  import type { MarkOptions } from '../../lib/engine/mark-options';
  import { DENSITY, FONT_SIZE, OPACITY } from '../../lib/options/limits';
  import { french } from '../../lib/text/french';
  import CheckboxField from '../primitives/CheckboxField.svelte';
  import Panel from '../primitives/Panel.svelte';
  import RangeField from '../primitives/RangeField.svelte';
  import AppearanceEditor from './AppearanceEditor.svelte';
  import FontPicker from './FontPicker.svelte';
  import MessageEditor from './MessageEditor.svelte';
  import SecretKeyField from './SecretKeyField.svelte';

  const OPACITY_STEP = 0.01;
  const DENSITY_STEP = 1;
  const FONT_SIZE_STEP = 2;

  let { options = $bindable(), verifying = false, disabled = false, fontName = '', selectFont }: {
    options: MarkOptions;
    verifying?: boolean;
    disabled?: boolean;
    fontName?: string;
    selectFont: (file: File | undefined) => boolean;
  } = $props();
</script>

<Panel element="aside" class="max-wide:order-2">
  <h2 class="mb-[1.3rem]">{verifying ? french.settings.verifyHeading : french.settings.markHeading}</h2>
  <fieldset class="min-w-0" {disabled}>
    <legend class="sr-only">{french.settings.legend}</legend>
    <MessageEditor bind:label={options.label} {verifying} />

    {#if !verifying}
      <RangeField id="opacity" label={french.settings.opacity} output={french.settings.opacityValue(options.opacity)}
        minimum={OPACITY.minimum} maximum={OPACITY.maximum} step={OPACITY_STEP} bind:value={options.opacity} />
      <RangeField id="density" label={french.settings.density} output={`${options.density}/${DENSITY.maximum}`}
        minimum={DENSITY.minimum} maximum={DENSITY.maximum} step={DENSITY_STEP} bind:value={options.density} />
      <RangeField id="font-size" label={french.settings.fontSize}
        output={french.settings.fontSizeValue(options.font_size)}
        minimum={FONT_SIZE.minimum} maximum={FONT_SIZE.maximum} step={FONT_SIZE_STEP} bind:value={options.font_size} />
      <CheckboxField label={french.settings.crossed} bind:checked={options.crossed} />
      <FontPicker name={fontName} select={selectFont} />
      <AppearanceEditor bind:appearance={options.appearance} />
      <hr class="my-[1.4rem] border-t border-control-line" />
      <CheckboxField label={french.settings.invisible} bind:checked={options.invisible} />
    {/if}

    <SecretKeyField bind:key={options.key} {verifying} />
  </fieldset>
</Panel>
