<script>
  // The title block every route opens with. Replaces the ad-hoc <h1> each module
  // grew its own way, so page titles share one size, one weight, one rhythm.
  //
  //   <PageHeader title="Journal" subtitle="42 trades">
  //     {#snippet actions()}<Button variant="primary">New trade</Button>{/snippet}
  //   </PageHeader>
  // props: eyebrow, title, subtitle, actions (snippet), children (extra row under the title),
  // inline (snippet placed on the title line, after the titles: the V2 segmented page tabs),
  // kicker (snippet in place of the eyebrow text: the V2 status chips over the title),
  // subline (snippet in place of the subtitle text: a V2 subtitle with mono figures)
  let { eyebrow = '', title = '', subtitle = '', actions, children, inline, kicker, subline } = $props();
</script>

<header class="page-header">
  <div class="row">
    <div class="titles">
      {#if kicker}<div class="kicker">{@render kicker()}</div>{:else if eyebrow}<span class="eyebrow">{eyebrow}</span>{/if}
      <h1>{title}</h1>
      {#if subline}<p>{@render subline()}</p>{:else if subtitle}<p>{subtitle}</p>{/if}
    </div>
    {#if inline}
      <div class="inline">{@render inline()}</div>
    {/if}
    {#if actions}
      <div class="actions">{@render actions()}</div>
    {/if}
  </div>
  {@render children?.()}
</header>

<style>
  .page-header {
    margin-bottom: var(--space-6);
  }

  .row {
    display: flex;
    align-items: flex-start;
    justify-content: space-between;
    gap: var(--space-4);
    flex-wrap: wrap;
  }
  .titles {
    min-width: 0;
  }

  h1 {
    margin: 0;
    color: var(--text);
    font-size: var(--fs-page-title);
    font-weight: var(--fw-medium);
    letter-spacing: -0.025em;
    line-height: var(--lh-tight);
  }
  p {
    margin: var(--space-1) 0 0;
    color: var(--dim);
    font-size: var(--text-sm);
    line-height: var(--lh-tight);
  }
  .eyebrow {
    display: block;
    margin-bottom: var(--space-1);
    color: var(--dim);
    font-size: 10px;
    font-weight: var(--fw-medium);
    letter-spacing: 0.08em;
    line-height: 1.2;
    text-transform: uppercase;
  }

  .kicker {
    display: flex;
    flex-wrap: wrap;
    align-items: center;
    gap: 6px;
    margin-bottom: 6px;
  }

  .actions {
    display: flex;
    align-items: center;
    gap: var(--space-2);
    flex: none;
  }
  /* Title line with page tabs: the tabs sit after the titles, the actions go to the right. */
  .row:has(> .inline) {
    align-items: center;
    justify-content: flex-start;
  }
  .inline {
    display: flex;
    align-items: center;
    min-width: 0;
    margin-left: var(--space-4);
  }
  .inline + .actions {
    margin-left: auto;
  }
  @media (max-width: 767px) {
    .inline {
      flex: 1 1 100%;
      margin-left: 0;
    }
    .actions {
      flex: 1 1 100%;
      min-width: 0;
      flex-wrap: wrap;
    }
    .actions > :global(*) { max-width: 100%; }
  }
</style>
