<script>
  // Frame shared by every Lab page: dependency guard, module menu (studies, universes, the Lab
  // settings), title, and the public demo notice (the Lab reads only there).
  import RequireModule from '$lib/modules/RequireModule.svelte';
  import ModuleNav from '$lib/ui/ModuleNav.svelte';
  import PageHeader from '$lib/ui/PageHeader.svelte';
  import Icon from '$lib/ui/Icon.svelte';
  import LabSettings from './LabSettings.svelte';
  import { NAV_LINKS } from './api.js';
  import { labDemo, checkDemo } from './demo.svelte.js';
  import { t } from '$lib/i18n';
  import './lab-v2.css';

  // props: title, subtitle, actions (snippet), header (snippet under the title), children
  let { title = '', subtitle = '', actions, header, children } = $props();

  let settingsOpen = $state(false);

  checkDemo();
</script>

<RequireModule module="lab">
  <div class="page lab-module">
    <div class="navrow">
      <ModuleNav links={NAV_LINKS} label="lab.nav.label" />
      <button type="button" class="lab-ico" title={$t('lab.settings.title')} aria-label={$t('lab.settings.title')} onclick={() => (settingsOpen = true)}>
        <Icon name="settings" size={15} />
      </button>
    </div>
    <PageHeader {title} {subtitle} {actions}>
      {@render header?.()}
    </PageHeader>
    {#if labDemo.on}
      <p class="demo-note"><Icon name="info" size={14} />{$t('lab.demoNote')}</p>
    {/if}
    {@render children?.()}
    <LabSettings bind:open={settingsOpen} />
  </div>
</RequireModule>

<style>
  .page {
    height: 100%;
    display: flex;
    flex-direction: column;
    gap: var(--space-3);
    /* The tail clears the floating back-to-top and assistant buttons, so the last card can
       scroll out from under them; the right gutter is as wide as that back-to-top pill and
       its margin, so it never sits on a card's controls while the page scrolls. */
    padding: var(--space-6) calc(var(--space-8) * 2 + var(--space-1)) calc(var(--space-8) * 4) var(--space-6);
    overflow-y: auto;
  }
  .navrow {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-2);
  }
  .navrow > .lab-ico {
    margin-top: var(--space-1);
  }
  .demo-note {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    margin: 0;
    padding: var(--space-2) var(--space-3);
    border-radius: var(--radius-md);
    background: var(--warn-bg);
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  @media (max-width: 767px) {
    .page {
      min-width: 0;
      overflow-x: clip;
      padding: var(--space-4) var(--space-4) calc(72px + env(safe-area-inset-bottom));
    }
    .navrow > :global(.modnav) {
      flex: 1;
      min-width: 0;
    }
  }
</style>
