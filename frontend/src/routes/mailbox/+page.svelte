<script>
  // Mailbox module. Reads newsletters, news mail and broker mail from IMAP mailboxes
  // you connect, groups them by sender and category, and keeps a curated store of the
  // newsletters you follow. Read-only against the mail server; credentials live in the
  // vault; remote images never load unless asked.
  import { onMount } from 'svelte';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import Button from '$lib/ui/Button.svelte';
  import Tabs from '$lib/ui/Tabs.svelte';
  import ErrorText from '$lib/ui/ErrorText.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import RequireModule from '$lib/modules/RequireModule.svelte';
  import MailPane from '$lib/modules/mailbox/MailPane.svelte';
  import StorePane from '$lib/modules/mailbox/StorePane.svelte';
  import MailboxesPane from '$lib/modules/mailbox/MailboxesPane.svelte';
  import { mailboxApi } from '$lib/modules/mailbox/api.js';
  import { t } from '$lib/i18n';
  import { pref } from '$lib/prefs.svelte.js';
  import '$lib/modules/mailbox/mailbox-v2.css';

  const TAB_KEY = 'otw.mailbox.tab';

  // The open tab, a user preference. Unset until the user picks one.
  const tabPref = pref(TAB_KEY, '');
  // First run: nothing is connected, so the useful screen is the one that fixes that.
  let firstRun = $state(false);
  const tab = $derived(tabPref.value || (firstRun ? 'mailboxes' : 'mail'));
  const setTab = (v) => (tabPref.value = v);
  let accounts = $state([]);
  let presets = $state([]);
  let counts = $state({ unread: 0, total: 0, pending_senders: 0 });
  let error = $state('');
  let fetching = $state(false);
  let refreshKey = $state(0);

  onMount(async () => {
    await reload();
    firstRun = !accounts.length;
  });

  async function reload() {
    try {
      const r = await mailboxApi.overview();
      accounts = r.accounts ?? [];
      presets = r.presets ?? [];
      counts = r.counts ?? counts;
      error = '';
    } catch (e) {
      error = e.message;
    }
  }

  async function fetchAll() {
    fetching = true;
    try {
      await mailboxApi.pollAll();
      await reload();
      refreshKey++;
    } catch (e) {
      error = e.message;
    } finally {
      fetching = false;
    }
  }

  const tabs = $derived([
    { id: 'mail', label: $t('mailbox.tab.mail') },
    { id: 'store', label: $t('mailbox.tab.store') },
    { id: 'mailboxes', label: $t('mailbox.tab.mailboxes') }
  ]);

  const subtitle = $derived(
    counts.total
      ? $t('mailbox.subtitle', { unread: counts.unread, total: counts.total })
      : $t('mailbox.subtitleEmpty')
  );

  // The tabs sit on the title line as a segmented control and the pending-sender nudge as a
  // warn chip beside Fetch now.
  // The subtitle with its figures in mono: the translated sentence cut around the two counts.
  const subParts = $derived.by(() => {
    const s = $t('mailbox.subtitle', { unread: '\u0001', total: '\u0002' });
    return s
      .split(/([\u0001\u0002])/)
      .filter(Boolean)
      .map((p) => (p === '\u0001' ? { n: counts.unread, lead: true } : p === '\u0002' ? { n: counts.total } : { s: p }));
  });
</script>

<RequireModule module="mailbox">
  <div class="page mailbox-page">
    <PageHeader
      title={$t('mailbox.title')}
      {subtitle}
      inline={inlineTabs}
      subline={counts.total ? countsLine : undefined}
    >
      {#snippet actions()}
        {#if counts.pending_senders > 0 && tab !== 'mail'}
          <button class="mb-pending" onclick={() => setTab('mail')}>
            <Icon name="user" size={13} />
            {$t('mailbox.pendingNudge', { count: counts.pending_senders })}
          </button>
        {/if}
        {#if accounts.length}
          <Button icon="refresh-cw" loading={fetching} onclick={fetchAll}>
            {$t('mailbox.fetchAll')}
          </Button>
        {/if}
      {/snippet}
    </PageHeader>
    {#snippet inlineTabs()}
      <Tabs {tabs} bind:value={() => tab, setTab} ariaLabel={$t('mailbox.title')} variant="seg" />
    {/snippet}
    {#snippet countsLine()}
      {#each subParts as p, i (i)}{#if p.s !== undefined}{p.s}{:else}<span class="mb-num" class:lead={p.lead}>{p.n}</span>{/if}{/each}
    {/snippet}

    {#if error}<ErrorText {error} />{/if}

    {#if tab === 'mail'}
      <MailPane {accounts} {refreshKey} oncounts={reload} />
    {:else if tab === 'store'}
      <StorePane />
    {:else}
      <MailboxesPane {accounts} {presets} onreload={reload} />
    {/if}
  </div>
</RequireModule>

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
    padding: var(--space-6);
    gap: var(--space-4);
    overflow-y: auto;
  }
</style>
