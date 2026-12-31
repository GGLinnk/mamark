<script lang="ts">
  import LockKeyhole from '@lucide/svelte/icons/lock-keyhole';
  import ShieldCheck from '@lucide/svelte/icons/shield-check';
  import { french } from '../../lib/text/french';

  let { kind }: { kind: 'native' | 'web' } = $props();
</script>

<header class="flex items-center justify-between gap-4 border-b border-line px-[clamp(1rem,4vw,3rem)] py-[1.2rem]">
  <a class="inline-flex items-center justify-center gap-[0.6rem] text-[1.4rem] text-brand" href="./">
    <ShieldCheck size={26} /><strong>mamark</strong>
  </a>
  <span class="inline-flex items-center justify-center gap-[0.6rem] text-[0.8rem] text-muted max-narrow:text-[0.7rem]">
    <LockKeyhole size={14} /> {french.header.local} · {kind === 'native' ? french.header.native : french.header.web}
  </span>
</header>
