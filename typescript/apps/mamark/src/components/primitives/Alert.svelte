<script lang="ts">
  const TONES = {
    status: { role: 'status', classes: 'border-success-line bg-success' },
    error: { role: 'alert', classes: 'border-danger-line bg-danger wrap-anywhere text-danger-text' },
  } as const;

  let { tone, text }: { tone: keyof typeof TONES; text: string } = $props();
</script>

<!-- Without a text, the element stays in the page and takes no room. -->
<p class={text && ['rounded-box border p-[0.8rem]', TONES[tone].classes]} role={TONES[tone].role}
  data-message={tone}>{text}</p>
