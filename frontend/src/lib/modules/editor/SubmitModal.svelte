<script>
  import Modal from '$lib/ui/Modal.svelte';
  import Dropdown from '$lib/ui/Dropdown.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import { submitDoc } from './submit-api.js';
  import { t, intlLocale } from '$lib/i18n';
  import ErrorText from '$lib/ui/ErrorText.svelte';

  // props:
  //   open (bindable) — modal visibility
  //   doc  — { title, icon, layout, html, source_json } snapshot to submit
  let { open = $bindable(false), doc = null } = $props();

  // Common UI languages (native names — proper nouns, not translated); the value is the
  // code sent to the pipeline.
  const LANGUAGES = [
    { code: 'en', label: 'English' },
    { code: 'fr', label: 'Français' },
    { code: 'es', label: 'Español' },
    { code: 'de', label: 'Deutsch' },
    { code: 'it', label: 'Italiano' },
    { code: 'pt', label: 'Português' }
  ];

  let language = $state('en');
  let categories = $state([]);
  let catDraft = $state('');
  let showAuthor = $state(false);
  let authorName = $state('');
  let authorEmail = $state('');
  let submitting = $state(false);
  let result = $state(null); // null | 'ok' | error string

  // The form (and the field holding focus) is gone once sent: focus goes to Close, so Esc
  // and ⌘/Ctrl + ↵ still reach the dialog.
  let closeBtn = $state(null);
  $effect(() => {
    if (result === 'ok' && closeBtn) closeBtn.focus();
  });

  // The submission date is stamped server-side; we show today for the user's reference only.
  const today = new Date().toLocaleDateString($intlLocale, { dateStyle: 'long' });

  // Reset transient state each time the modal opens.
  $effect(() => {
    if (open) {
      language = 'en';
      categories = [];
      catDraft = '';
      showAuthor = false;
      authorName = '';
      authorEmail = '';
      submitting = false;
      result = null;
    }
  });

  function addCategory() {
    const c = catDraft.trim();
    if (c && !categories.includes(c)) categories = [...categories, c];
    catDraft = '';
  }

  function onCatKeydown(e) {
    // ⌘/Ctrl + ↵ is the dialog's confirm (submit), not "add this category".
    if ((e.key === 'Enter' && !e.metaKey && !e.ctrlKey) || e.key === ',') {
      e.preventDefault();
      addCategory();
    }
  }

  function removeCategory(c) {
    categories = categories.filter((x) => x !== c);
  }

  async function submit() {
    if (!doc || submitting) return;
    submitting = true;
    result = null;
    try {
      await submitDoc({
        title: doc.title,
        icon: doc.icon ?? null,
        layout: doc.layout ?? 'normal',
        html: doc.html,
        source_json: doc.source_json,
        language,
        categories,
        author_name: showAuthor && authorName.trim() ? authorName.trim() : null,
        author_email: showAuthor && authorEmail.trim() ? authorEmail.trim() : null
      });
      result = 'ok';
    } catch (e) {
      result = e?.message ?? $t('editor.submitModal.submissionFailed');
    } finally {
      submitting = false;
    }
  }
</script>

<Modal bind:open title={$t('editor.submitModal.title')} size="md">
  {#if result === 'ok'}
    <div class="done">
      <span class="done-ico"><Icon name="check" size={20} /></span>
      <p>{$t('editor.submitModal.submittedBody')}</p>
    </div>
  {:else}
    <div class="form">
      <p class="lead">{$t('editor.submitModal.lead')}</p>

      <div class="field">
        <span class="lbl">{$t('editor.submitModal.language')}</span>
        <Dropdown
          bind:value={language}
          ariaLabel={$t('editor.submitModal.language')}
          options={LANGUAGES.map((l) => ({ value: l.code, label: l.label }))}
        />
      </div>

      <div class="field">
        <span class="lbl">{$t('editor.submitModal.categories')}</span>
        <div class="cat-input">
          <input
            type="text"
            bind:value={catDraft}
            onkeydown={onCatKeydown}
            placeholder={$t('editor.submitModal.categoryPlaceholder')}
          />
          <button type="button" class="add" onclick={addCategory} disabled={!catDraft.trim()}>
            {$t('editor.submitModal.add')}
          </button>
        </div>
        {#if categories.length}
          <div class="chips">
            {#each categories as c (c)}
              <span class="chip">
                {c}
                <button type="button" onclick={() => removeCategory(c)} aria-label={$t('editor.submitModal.removeCategory', { name: c })}>
                  <Icon name="x" size={12} />
                </button>
              </span>
            {/each}
          </div>
        {/if}
      </div>

      <div class="field">
        <span class="lbl">{$t('editor.submitModal.date')}</span>
        <span class="date">{today}</span>
      </div>

      {#if showAuthor}
        <label class="field">
          <span class="lbl">{$t('editor.submitModal.name')} <em>{$t('editor.submitModal.optional')}</em></span>
          <input type="text" bind:value={authorName} placeholder={$t('editor.submitModal.yourName')} />
        </label>
        <label class="field">
          <span class="lbl">{$t('editor.submitModal.email')} <em>{$t('editor.submitModal.optional')}</em></span>
          <input type="email" bind:value={authorEmail} placeholder="you@example.com" />
        </label>
      {:else}
        <button type="button" class="link" onclick={() => (showAuthor = true)}>
          {$t('editor.submitModal.addNameEmail')}
        </button>
      {/if}

      {#if result && result !== 'ok'}
        <ErrorText error={result} />
      {/if}
    </div>
  {/if}

  {#snippet footer()}
    {#if result === 'ok'}
      <button class="primary" bind:this={closeBtn} onclick={() => (open = false)}>{$t('editor.submitModal.close')}</button>
    {:else}
      <button class="ghost" onclick={() => (open = false)} disabled={submitting}>{$t('common.cancel')}</button>
      <button class="primary" onclick={submit} disabled={submitting}>
        {submitting ? $t('editor.submitModal.submitting') : $t('editor.submitModal.submit')}
      </button>
    {/if}
  {/snippet}
</Modal>

<style>
  .form {
    display: flex;
    flex-direction: column;
  }
  .lead {
    margin: 0;
  }
  .field {
    display: flex;
    flex-direction: column;
  }
  .lbl em {
    font-weight: var(--fw-normal);
    font-style: normal;
  }
  input {
    width: 100%;
  }
  .cat-input {
    display: flex;
    gap: var(--space-2);
  }
  .cat-input input {
    flex: 1;
  }
  .add {
    padding: 0 var(--space-3);
    cursor: pointer;
  }
  .add:disabled {
    opacity: 0.5;
    cursor: default;
  }
  .chips {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-1);
    margin-top: var(--space-1);
  }
  .chip {
    display: inline-flex;
    align-items: center;
    gap: var(--space-1);
    padding: 2px var(--space-1) 2px var(--space-2);
  }
  .chip button {
    background: transparent;
    border: none;
    color: var(--muted);
    cursor: pointer;
    display: inline-flex;
    padding: 2px;
  }
  .chip button:hover {
    color: var(--text);
    background: var(--surface);
  }
  .link {
    align-self: flex-start;
    background: transparent;
    border: none;
    cursor: pointer;
    padding: 0;
  }
  .done {
    display: flex;
    align-items: center;
    gap: var(--space-3);
  }
  .done-ico {
    flex-shrink: 0;
  }
  .done p {
    margin: 0;
  }
  /* .primary / .ghost inherit the app-wide button styling from components.css. */
  /* ── Design V2 (MODALS.md §4): labels 12/500 above sunken fields without a frame, the
     Add button and the category chips sunken, the optional fields link in teal. ── */
  :global(:root) .form {
    gap: 14px;
  }
  :global(:root) .field {
    gap: 6px;
  }
  :global(:root) .lead {
    color: var(--text-muted);
    font-size: var(--text-13);
    line-height: 1.5;
  }
  :global(:root) .lbl {
    color: var(--text-secondary);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  :global(:root) .lbl em {
    color: var(--text-muted);
  }
  :global(:root) input {
    height: 40px;
    padding: 0 var(--space-3);
    border: none;
    border-radius: var(--radius-md);
    background: var(--field-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) input:focus {
    background: var(--field-bg-focus);
    scale: var(--focus-scale);
  }
  :global(:root) .add {
    height: 40px;
    border: none;
    border-radius: var(--radius-md);
    background: var(--bg-sunken);
    color: var(--text-secondary);
    font-size: var(--text-13);
    font-weight: var(--weight-medium);
  }
  :global(:root) .add:hover:not(:disabled) {
    background: var(--bg-kbd);
    color: var(--text-primary);
  }
  :global(:root) .add:focus-visible {
    outline: none;
    background: var(--focus-bg);
    scale: var(--focus-scale-btn);
  }
  :global(:root) .chip {
    border: none;
    border-radius: var(--radius-pill);
    background: var(--bg-sunken);
    color: var(--text-primary);
    font-size: var(--text-12);
  }
  :global(:root) .chip button {
    border-radius: var(--radius-pill);
  }
  :global(:root) .date {
    color: var(--text-primary);
    font-family: var(--font-mono);
    font-size: var(--text-13);
  }
  :global(:root) .link {
    color: var(--text-link);
    font-size: var(--text-13);
  }
  :global(:root) .link:hover {
    text-decoration: underline;
  }
  :global(:root) .done-ico {
    color: var(--text-link);
  }
  :global(:root) .done p {
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  @media (prefers-reduced-motion: reduce) {
    :global(:root) input:focus,
    :global(:root) .add:focus-visible {
      scale: none;
    }
  }
</style>
