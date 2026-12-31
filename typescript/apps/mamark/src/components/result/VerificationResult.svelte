<script lang="ts">
  import type { Verification } from '../../lib/engine/verification';
  import { french } from '../../lib/text/french';
  import Panel from '../primitives/Panel.svelte';

  let { outcome }: { outcome: Verification } = $props();
</script>

<Panel>
  <h2>{outcome.detected ? french.result.detected : french.result.notDetected}</h2>
  <p>{french.result.agreement(outcome.matching_bits, outcome.total_bits, outcome.matching_carriers)}</p>
  <p>{french.result.limit}</p>
</Panel>
