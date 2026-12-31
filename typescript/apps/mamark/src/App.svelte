<script lang="ts">
  import { onDestroy } from 'svelte';
  import { engine } from '@engine';
  import PreviewPanel from './components/preview/PreviewPanel.svelte';
  import ExportPanel from './components/result/ExportPanel.svelte';
  import VerificationResult from './components/result/VerificationResult.svelte';
  import Settings from './components/settings/Settings.svelte';
  import ActionBar from './components/shell/ActionBar.svelte';
  import AppFooter from './components/shell/AppFooter.svelte';
  import AppHeader from './components/shell/AppHeader.svelte';
  import MessageSlot from './components/shell/MessageSlot.svelte';
  import ModeTabs from './components/shell/ModeTabs.svelte';
  import SourcePicker from './components/source/SourcePicker.svelte';
  import { DocumentSession } from './lib/state/document-session.svelte';
  import { french } from './lib/text/french';

  const session = new DocumentSession(engine);
  session.follow();
  onDestroy(() => session.dispose());
</script>

<svelte:head><title>{french.document.title}</title></svelte:head>

<div class="min-h-dvh pt-[env(safe-area-inset-top,0px)] pr-[env(safe-area-inset-right,0px)]
  pb-[env(safe-area-inset-bottom,0px)] pl-[env(safe-area-inset-left,0px)]">
  <AppHeader kind={engine.kind} />
  <main class="m-auto w-[min(1400px,100%)] p-[clamp(1rem,3vw,2.5rem)]">
    <div>
      <h1 class="text-[clamp(1.5rem,3vw,2.2rem)] font-bold tracking-[-0.04em]">{french.intro.heading}</h1>
      <p class="mt-2 text-muted">{french.intro.lead}</p>
    </div>
    <ModeTabs bind:mode={session.mode} disabled={session.busy} />
    <div class="grid grid-cols-[minmax(0,1fr)_minmax(280px,350px)] items-start gap-5 max-wide:grid-cols-1">
      <div class="grid min-w-0 gap-5">
        <SourcePicker name={session.source?.name ?? ''} disabled={session.busy}
          select={file => session.selectSource(file)} />
        <PreviewPanel original={session.originalUrl} preview={session.previewUrl} loading={session.previewLoading}
          error={session.previewError} textMissing={session.textMissing} kind={engine.kind}
          verifying={session.mode === 'verify'} />
      </div>
      <Settings bind:options={session.options} verifying={session.mode === 'verify'} disabled={session.busy}
        fontName={session.font?.name ?? ''} selectFont={file => session.selectFont(file)} />
    </div>
    <ActionBar mode={session.mode} busy={session.busy} ready={session.canProcess} run={() => session.process()} />
    <MessageSlot error={session.error} status={session.status} />
    <AppFooter />
    <!-- Results come last, so that nothing moves when they appear or go. -->
    {#if session.outputUrl}<ExportPanel url={session.outputUrl} save={() => session.save()} />{/if}
    {#if session.outcome}<VerificationResult outcome={session.outcome} />{/if}
  </main>
</div>
