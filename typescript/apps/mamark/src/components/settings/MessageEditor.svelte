<script lang="ts">
  import { untrack } from 'svelte';
  import { recipientLabel } from '../../lib/recipient/recipient-label';
  import { emptyRecipient, type RecipientMessage } from '../../lib/recipient/recipient-message';
  import { french } from '../../lib/text/french';

  type MessageMode = 'text' | 'recipient';

  let { label = $bindable(), verifying = false }: { label: string; verifying?: boolean } = $props();
  let mode = $state<MessageMode>('text');
  /** The free text to restore when the recipient mode is left. */
  let freeText = '';
  let fields = $state(emptyRecipient());
  const composed = $derived(recipientLabel(fields));

  $effect.pre(() => {
    if (mode !== 'recipient' || verifying) return;
    const next = composed.label;
    // Writing the bound label reads it on the way, which must not make the effect depend on it.
    untrack(() => { label = next; });
  });

  function changeMode(event: Event): void {
    if (mode === 'text') freeText = label;
    mode = (event.currentTarget as HTMLSelectElement).value as MessageMode;
    if (mode === 'text') label = freeText;
  }
</script>

{#snippet textField(id: string, caption: string, field: keyof RecipientMessage)}
  <label class="field-caption block" for={id}>{caption}</label>
  <input {id} type="text" bind:value={fields[field]} autocomplete="off" />
{/snippet}

{#snippet dateField(id: string, caption: string, field: keyof RecipientMessage)}
  <div class="min-w-0">
    <label class="field-caption block" for={id}>{caption}</label>
    <input {id} type="date" bind:value={fields[field]} />
  </div>
{/snippet}

{#if !verifying}
  <label class="field-caption block" for="message-mode">{french.message.mode}</label>
  <select id="message-mode" value={mode} onchange={changeMode}>
    <option value="text">{french.message.freeText}</option>
    <option value="recipient">{french.message.recipientMode}</option>
  </select>
  {#if mode === 'recipient'}
    {@render textField('recipient-name', french.message.recipient, 'recipient')}
    {@render textField('recipient-purpose', french.message.purpose, 'purpose')}
    {@render textField('document-owner', french.message.owner, 'owner')}
    <div class="grid grid-cols-2 gap-2">
      {@render dateField('valid-from', french.message.validFrom, 'validFrom')}
      {@render dateField('valid-until', french.message.validUntil, 'validUntil')}
    </div>
    {@render textField('copy-reference', french.message.reference, 'reference')}
    <small class="mt-2">{french.message.validityNotice}</small>
    <!-- The room of a two-line refusal, empty when the message is accepted. -->
    <p class="h-[2.4rem] overflow-y-auto text-[0.8rem] leading-normal text-danger-text" role="status">
      {composed.error}
    </p>
  {/if}
{/if}

<label class="field-caption block" for="mark-label">{french.message.label}</label>
<textarea id="mark-label" rows="3" bind:value={label}
  readonly={mode === 'recipient' && !verifying}
  placeholder={french.message.placeholder}
  aria-describedby="message-help"></textarea>
<small class="mt-2" id="message-help">{french.message.capacity(Array.from(label).length)}</small>
