<script lang="ts">
  import { french } from '../../lib/text/french';
  import Alert from '../primitives/Alert.svelte';

  let { error, status }: { error: string; status: string } = $props();
</script>

<!-- The room of one message, two lines on a narrow screen: a longer one scrolls inside.
  Without a message, it lists the keyboard shortcuts where there is a keyboard. -->
<div class="h-[3.4rem] overflow-y-auto max-narrow:h-20">
  {#if error}<Alert tone="error" text={error} />{/if}
  <!-- Always there, so that a screen reader announces the status written into it. -->
  <Alert tone="status" text={error ? '' : status} />
  {#if !error && !status}
    <p class="text-[0.8rem] leading-normal text-muted pointer-coarse:hidden">{french.shortcuts.summary}</p>
  {/if}
</div>
