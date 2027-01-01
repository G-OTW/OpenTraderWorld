<script>
  // Hero band (DESIGN.md §3): the dark band that carries a screen's key information
  // (session ring, net worth, up next…). Design V2 only: its colours are V2 tokens.
  //
  //   <HeroBand label="Today">
  //     <div class="band-col">…</div>
  //     <div class="band-col">…</div>
  //   </HeroBand>
  //
  // Each `.band-col` takes an equal share and wraps under the others when narrow; a
  // column after the first is set off by the band hairline. `.band-label` is the small
  // mint caption heading a column. `.band-col.raised` is the darker side panel.
  //
  // The content sits in a dark token scope (`.otw-scope-dark`, a `display: contents`
  // wrapper so the columns stay the band's flex items): up / down, chips, kbd hints and
  // shared components resolve their dark values on the band, whatever the page theme.
  // The text, line and grid tokens then point at the on-band values. A canvas chart
  // reads them off its own element (`TimeSeries scoped`).
  let { label = '', children } = $props();
</script>

<section class="hero-band" aria-label={label || undefined}>
  <div class="band-scope otw-scope-dark">
    {@render children?.()}
  </div>
</section>

<style>
  .hero-band {
    display: flex;
    flex-wrap: wrap;
    gap: var(--space-5);
    margin-bottom: var(--space-3);
    padding: var(--space-5);
    border-radius: var(--radius-xl);
    background: var(--bg-band);
    color: var(--text-on-band);
    box-shadow: var(--shadow-band);
    overflow: hidden;
  }
  /* Two classes deep so it outranks the scope rules of otw-tokens / otw-bridge. */
  .hero-band .band-scope {
    display: contents;
    --text: var(--text-on-band);
    --text-primary: var(--text-on-band);
    --muted: var(--text-on-band-muted);
    --dim: var(--text-on-band-muted);
    --faint: var(--text-on-band-muted);
    --text-secondary: var(--text-on-band-muted);
    --text-muted: var(--text-on-band-muted);
    --text-link: var(--text-on-band-accent);
    --border: var(--border-band);
    --border-subtle: var(--border-band);
    --grid-line: var(--border-band);
    --chart-grid: var(--border-band);
    --bg-sunken: var(--bg-band-raised);
    --surface: var(--bg-band);
    /* Fields on the band: the raised band ground at rest, a mint share of it on focus (focus C). */
    --field-bg: var(--bg-band-raised);
    --field-bg-focus: color-mix(in srgb, var(--text-on-band-accent) 14%, var(--bg-band-raised));
    --field-sep-focus: var(--border-band);
    --field-accent: var(--text-on-band-accent);
    --focus-bg: var(--field-bg-focus);
    color: var(--text-on-band);
  }
  /* Low specificity: a page sizes its own columns with one class. */
  .hero-band :global(:where(.band-col)) {
    flex: 1 1 280px;
    min-width: 0;
  }
  .hero-band :global(.band-col + .band-col) {
    padding-left: var(--space-5);
    box-shadow: inset 1px 0 0 var(--border-band);
  }
  /* The darker side panel (MyWealth KPIs): bleeds to the band edge on three sides. */
  .hero-band :global(.band-col.raised) {
    margin: calc(-1 * var(--space-5)) calc(-1 * var(--space-5)) calc(-1 * var(--space-5)) 0;
    padding: var(--space-3) var(--space-5);
    background: color-mix(in srgb, var(--bg-band) 55%, var(--bg-header));
  }
  .hero-band :global(.band-label) {
    color: var(--text-on-band-accent);
    font-size: var(--text-12);
    font-weight: var(--weight-medium);
  }
  @media (max-width: 767px) {
    .hero-band :global(.band-col + .band-col) {
      padding-left: 0;
      box-shadow: inset 0 1px 0 var(--border-band);
      padding-top: var(--space-4);
    }
    .hero-band :global(.band-col.raised) {
      margin: 0 calc(-1 * var(--space-5)) calc(-1 * var(--space-5));
      padding: var(--space-3) var(--space-5);
    }
  }
</style>
