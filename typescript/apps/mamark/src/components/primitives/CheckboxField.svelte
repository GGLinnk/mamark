<script lang="ts">
  let { label, checked = $bindable(false), onchange }: {
    label: string;
    checked?: boolean;
    onchange?: (checked: boolean) => void;
  } = $props();
</script>

<label class="field-caption flex min-h-11 items-center gap-[0.65rem]">
  <input type="checkbox" bind:checked onchange={event => onchange?.(event.currentTarget.checked)} />
  {label}
</label>
