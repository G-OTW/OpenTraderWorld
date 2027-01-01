<script>
  // Lab settings, reached from the Lab menu. Sandbox: the optional code service, its
  // installed packages, and the extra packages added at its next image build. The rebuild is
  // a host command the app never runs: it is shown to copy.
  import Modal from '$lib/ui/Modal.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Skeleton from '$lib/ui/Skeleton.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import CopyCommand from './CopyCommand.svelte';
  import { labApi } from './api.js';
  import { labDemo } from './demo.svelte.js';
  import { parseExtraPackages } from './logic.js';
  import { t } from '$lib/i18n';

  // props: open (bindable)
  let { open = $bindable(false) } = $props();

  let status = $state(null);
  let text = $state('');
  let loading = $state(false);
  let busy = $state(false);
  let error = $state('');

  const parsed = $derived(parseExtraPackages(text));
  const dirty = $derived(!!status && parsed.extra.join('\n') !== (status.extra ?? []).join('\n'));

  function apply(s) {
    status = s;
    text = (s.extra ?? []).join('\n');
  }

  $effect(() => {
    if (!open || labDemo.on) return;
    loading = true;
    error = '';
    labApi
      .sandboxStatus()
      .then(apply)
      .catch((e) => (error = e.message))
      .finally(() => (loading = false));
  });

  async function save() {
    if (parsed.bad.length || labDemo.on) return;
    busy = true;
    try {
      apply(await labApi.saveSandboxPackages(parsed.extra));
      error = '';
    } catch (e) {
      error = e.message;
    } finally {
      busy = false;
    }
  }
</script>

<Modal bind:open title={$t('lab.settings.title')} size="md" dirty={dirty}>
  <section class="sec">
    <header>
      <h3>{$t('lab.sandbox.title')}</h3>
      {#if status}
        <Badge tone={status.available ? 'success' : 'neutral'}>{status.available ? $t('lab.sandbox.running') : $t('lab.sandbox.off')}</Badge>
      {/if}
    </header>
    <p class="lab-muted">{$t('lab.sandbox.intro')}</p>

    {#if labDemo.on}
      <p class="lab-muted">{$t('lab.sandbox.demo')}</p>
    {:else if loading && !status}
      <Skeleton height="8rem" />
    {:else if status}
      {#if !status.available}
        <div class="note">
          <p>{$t('lab.sandbox.optional')}</p>
          {#if status.command}<CopyCommand command={status.command} />{/if}
        </div>
      {/if}
      {#if status.needs_rebuild}
        <div class="note">
          <p>{$t('lab.sandbox.needsRebuild')}</p>
          {#if status.command}<CopyCommand command={status.command} />{/if}
        </div>
      {/if}

      <h4>{$t('lab.sandbox.installed')}</h4>
      {#if !status.packages?.length}
        <p class="lab-muted">{$t('lab.sandbox.noPackages')}</p>
      {:else}
        <ul class="pkgs">
          {#each status.packages as p (p.name)}
            <li><span>{p.name}</span><span class="lab-num lab-muted">{p.version}</span></li>
          {/each}
        </ul>
      {/if}

      <h4>{$t('lab.sandbox.extra')}</h4>
      <p class="lab-muted">{$t('lab.sandbox.extraHint')}</p>
      <textarea
        class="lab-field code"
        rows="5"
        bind:value={text}
        disabled={labDemo.on}
        spellcheck="false"
        aria-label={$t('lab.sandbox.extra')}
        placeholder="arch&#10;ta-lib==0.8.4"
      ></textarea>
      {#if parsed.bad.length}
        <p class="bad">{$t('lab.sandbox.badLines', { lines: parsed.bad.join(', ') })}</p>
      {/if}
    {/if}
    <ErrorText {error} />
  </section>

  {#snippet footer()}
    <Button onclick={() => (open = false)}>{$t('common.close')}</Button>
    {#if !labDemo.on}
      <Button variant="primary" loading={busy} disabled={!status || !dirty || parsed.bad.length > 0} onclick={save}>{$t('common.save')}</Button>
    {/if}
  {/snippet}
</Modal>

<style>
  .sec {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .sec header {
    display: flex;
    align-items: center;
    gap: var(--space-2);
  }
  h3,
  h4 {
    margin: 0;
    color: var(--text-primary);
    font-size: var(--text-14);
    font-weight: var(--weight-semibold);
  }
  h4 {
    margin-top: var(--space-2);
    font-size: var(--text-13);
  }
  p {
    margin: 0;
  }
  .note {
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  .pkgs {
    display: grid;
    grid-template-columns: repeat(auto-fill, minmax(180px, 1fr));
    gap: var(--space-1) var(--space-4);
    margin: 0;
    padding: 0;
    list-style: none;
    font-size: var(--text-13);
  }
  .pkgs li {
    display: flex;
    justify-content: space-between;
    gap: var(--space-2);
    box-shadow: inset 0 -1px 0 var(--border-subtle);
  }
  :global(:root .lab-module) .code {
    height: auto;
    padding: var(--space-2) var(--space-3);
    font-family: var(--font-mono);
    font-size: var(--text-12);
    resize: vertical;
  }
  .bad {
    color: var(--down);
    font-size: var(--text-12);
  }
</style>
