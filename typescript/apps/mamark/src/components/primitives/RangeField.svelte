<script lang="ts">
  let { id, label, output, value = $bindable(), minimum, maximum, step }: {
    id: string;
    label: string;
    /** The current value, shown apart from the label when given. */
    output?: string;
    value: number;
    minimum: number;
    maximum: number;
    step: number;
  } = $props();
</script>

{#if output === undefined}
  <label class="field-caption block" for={id}>{label}</label>
{:else}
  <label class="field-caption flex justify-between gap-2" for={id}>{label} <output>{output}</output></label>
{/if}
<input {id} type="range" min={minimum} max={maximum} {step} bind:value />
