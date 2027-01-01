<script>
  /**
   * Password recovery instructions.
   *
   * There is no reset form here on purpose: OTW is a single-user app on the user's own
   * server, with no mailbox to send a link to and no second account to vouch for the first.
   * Any unauthenticated endpoint that could change a password would be a way in, so the
   * reset lives on the host shell instead (`otw-core reset-password`) and this page is only
   * the manual for it.
   */
  import '$lib/ui/auth-card.css';
  import { t } from '$lib/i18n';
  import { copyLog } from '$lib/ui/copyLog.js';
  import AuthShell from '$lib/ui/AuthShell.svelte';
  import Icon from '$lib/ui/Icon.svelte';

  // The compose project is named `opentraderworld`, so the core container is this by
  // default; the notes below cover a renamed one.
  const CONTAINER = 'opentraderworld-core-1';
  const BIN = '/app/otw-core';

  const reset = `docker exec -it ${CONTAINER} ${BIN} reset-password USERNAME`;
  const list = `docker exec ${CONTAINER} ${BIN} list-users`;
  const social = `docker exec ${CONTAINER} ${BIN} disable-social USERNAME`;
  const stdin = `printf '%s' 'my-new-password' | docker exec -i ${CONTAINER} ${BIN} reset-password USERNAME --stdin`;

  // V2 case cards: the question in bold, the explanation under it. The text is the same
  // translation, split after its first question mark (nothing to split: all of it is the question).
  function splitCase(text) {
    const m = /^(.*?[?？])\s*(.*)$/s.exec(text);
    return m ? [m[1], m[2]] : [text, ''];
  }

  // V2 notes: env var names (OTW_SECRET_KEY, DATABASE_URL) in mono. Same text, split for display.
  function envParts(text) {
    return text.split(/([A-Z][A-Z0-9]*_[A-Z0-9_]+)/);
  }

  const CASES = $derived([
    { q: $t('resetHelp.noUsername'), cmd: list },
    { q: $t('resetHelp.ownPassword'), cmd: stdin },
    { q: $t('resetHelp.social'), cmd: social },
    { q: $t('resetHelp.renamed'), cmd: 'docker ps' }
  ]);
  const NOTES = $derived([
    { icon: 'log-out', text: $t('resetHelp.note.sessions') },
    { icon: 'shield', text: $t('resetHelp.note.data') },
    { icon: 'code', text: $t('resetHelp.note.bare') }
  ]);
</script>

{#snippet command(cmd)}
  <div class="cmd">
    <span class="cmd-ps" aria-hidden="true">$</span>
    <code use:copyLog={cmd} title={$t('resetHelp.copy')}>{cmd}</code>
    <button type="button" class="cmd-copy" use:copyLog={cmd} title={$t('resetHelp.copy')}>
      <span class="cmd-idle"><Icon name="copy" size={14} strokeWidth={1.8} />{$t('common.copy')}</span>
      <span class="cmd-done"><Icon name="check" size={14} strokeWidth={2} />{$t('common.copied')}</span>
    </button>
  </div>
{/snippet}

<AuthShell wide>
<div class="auth-card wide">
  <a class="back-top" href="/login"><Icon name="arrow-left" size={14} strokeWidth={1.8} />{$t('resetHelp.back')}</a>
  <h1>{$t('resetHelp.title')}</h1>
  <p class="sub">{$t('resetHelp.intro')}</p>

  <ol>
    <li>{$t('resetHelp.step.shell')}</li>
    <li>
      {$t('resetHelp.step.run')}
      {@render command(reset)}
    </li>
    <li>{$t('resetHelp.step.signIn')}</li>
  </ol>

  <h2>{$t('resetHelp.more')}</h2>
  <dl>
    {#each CASES as c (c.cmd)}
      {@const [q, x] = splitCase(c.q)}
      <div class="case">
        <dt><span class="q">{q}</span>{#if x}{' '}<span class="x">{x}</span>{/if}</dt>
        <dd>{@render command(c.cmd)}</dd>
      </div>
    {/each}
  </dl>

  <ul class="notes">
    {#each NOTES as n (n.icon)}
      <li>
        <span class="note-ico"><Icon name={n.icon} size={14} strokeWidth={1.8} /></span>
        <span>{#each envParts(n.text) as part, i (i)}{#if i % 2}<span class="env">{part}</span>{:else}{part}{/if}{/each}</span>
      </li>
    {/each}
  </ul>

  <a class="link back-bottom" href="/login">
    <Icon name="arrow-left" size={14} strokeWidth={1.8} />{$t('resetHelp.back')}
  </a>
</div>
</AuthShell>

<style>
  /* The card is sized for a login form; this one carries commands, which must not wrap
     mid-flag. Everything else (border, type scale, links) stays the shared auth card. */
  .wide {
    max-width: 620px;
  }

  ol {
    margin-top: var(--space-6);
    padding-left: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-4);
  }
  ol li {
    color: var(--text);
    font-size: var(--text-sm);
    line-height: var(--lh-base);
  }

  h2 {
    margin-top: var(--space-8);
    color: var(--dim);
    font-size: var(--text-xs);
    font-weight: var(--fw-medium);
    letter-spacing: 0.06em;
    text-transform: uppercase;
  }

  dl {
    margin-top: var(--space-4);
  }
  dt {
    color: var(--text);
    font-size: var(--text-sm);
    line-height: var(--lh-base);
    margin-top: var(--space-4);
  }
  dd {
    margin: 0;
  }

  /* Click-to-copy: the command is long and typed nowhere else, so the whole block is the
     target (`copyLog` adds the cursor + a data-copied flash). */
  code {
    display: block;
    margin-top: var(--space-2);
    padding: var(--space-3);
    background: var(--surface-2);
    border: var(--hairline) solid var(--border);
    font-family: var(--font-mono, ui-monospace, SFMono-Regular, Menlo, monospace);
    font-size: var(--text-xs);
    line-height: var(--lh-base);
    color: var(--text);
    overflow-x: auto;
    white-space: pre;
  }
  code:global([data-copied]) {
    border-color: var(--green);
  }
  @media (max-width: 767px) {
    code { white-space: pre-wrap; overflow-wrap: anywhere; }
  }

  .notes {
    margin-top: var(--space-6);
    padding-left: var(--space-4);
    display: flex;
    flex-direction: column;
    gap: var(--space-2);
  }
  .notes li {
    color: var(--dim);
    font-size: var(--text-xs);
    line-height: var(--lh-base);
  }
  /* Phone: a little more room for the fields inside the card, and touch-sized links. */
  @media (max-width: 480px) {
    .auth-card {
      padding: var(--space-6) var(--space-4);
    }
    a.link {
      display: inline-flex;
      align-items: center;
      min-height: 44px;
    }
  }
</style>
