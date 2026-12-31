<script lang="ts">
  import Eye from '@lucide/svelte/icons/eye';
  import EyeOff from '@lucide/svelte/icons/eye-off';
  import RefreshCw from '@lucide/svelte/icons/refresh-cw';
  import { freshKey } from '../../lib/options/secret-key';
  import { french } from '../../lib/text/french';
  import Button from '../primitives/Button.svelte';

  let { key = $bindable(), verifying = false }: { key: string; verifying?: boolean } = $props();
  let revealed = $state(false);
</script>

<label class="field-caption block" for="secret-key">{french.secretKey.label}</label>
<div class="flex items-center gap-[0.2rem]">
  <input id="secret-key" type={revealed ? 'text' : 'password'} bind:value={key}
    autocomplete="off" autocapitalize="none" spellcheck={false} />
  <Button variant="icon" aria-label={french.secretKey.reveal} onclick={() => revealed = !revealed}>
    {#if revealed}<EyeOff size={18} />{:else}<Eye size={18} />{/if}
  </Button>
  {#if !verifying}
    <Button variant="icon" aria-label={french.secretKey.generate} onclick={() => key = freshKey()}>
      <RefreshCw size={18} />
    </Button>
  {/if}
</div>
<small class="mt-2">{french.secretKey.advice}</small>
