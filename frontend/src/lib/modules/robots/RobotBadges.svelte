<script>
  // A robot's state at a glance, the same everywhere it is shown: the status dot, where its
  // orders go (simulated, paper, testnet, live), what its guards hold, whether it is armed.
  import Badge from '$lib/ui/Badge.svelte';
  import { t } from '$lib/i18n';
  import { envTone, robotState, stateTone } from './fleet.js';

  // `chip`: the state reads as a tinted chip (the V2 identity band); elsewhere dot + word.
  let { robot, chip = false } = $props();

  const state = $derived(robotState(robot));
  const guardTone = $derived(robot?.guard === 'halt' ? 'danger' : 'warn');
</script>

<span class="badges" class:as-chip={chip}>
  <!-- Dot and word read as one unit: the state. -->
  <span class="state" class:on={stateTone(state) === 'ok'}>
    <span class="dot {stateTone(state)}" title={$t(`robots.state.${state}`)}></span>
    <span class="word">{$t(`robots.state.${state}`)}</span>
  </span>
  <!-- Simulated is the default and says nothing: the tag only marks where real orders go. -->
  {#if robot?.environment && robot.environment !== 'simulated'}
    <Badge tone={envTone(robot.environment)}>{$t(`robots.env.${robot.environment}`)}</Badge>
  {/if}
  {#if robot?.guard}
    <Badge tone={guardTone} icon="shield" title={robot.guard_holds ?? ''}>{robot.guard === 'halt' || robot.guard === 'pause' ? $t(`robots.guard.badge.${robot.guard}`) : robot.guard}</Badge>
  {/if}
  {#if robot?.environment && robot.environment !== 'simulated'}
    <Badge tone={robot.armed ? 'success' : 'neutral'}>{robot.armed ? $t('robots.armed') : $t('robots.disarmed')}</Badge>
  {/if}
</span>

<style>
  .badges {
    display: inline-flex;
    flex-wrap: wrap;
    align-items: center;
    gap: var(--space-1) var(--space-2);
  }
  .state {
    display: inline-flex;
    align-items: center;
    gap: var(--space-2);
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: var(--muted);
    flex: none;
  }
  .word {
    font-weight: var(--fw-normal);
  }
  .state.on .word {
    font-weight: var(--fw-medium);
    color: var(--text);
  }
  /* Tags in mono: environment, guard and arming are codes, not prose.
     The accent belongs to orientation, so the paper tag reads in neutral ink. */
  .badges :global(.badge.accent) {
    border-color: var(--border-control);
  }

  /* Design V2 chips (BOTS.md §2.5): mono 11/500, radius 5, filled, no hairline. LIVE in the
     down colours, TESTNET and paper (sandbox) in warn, ARMED mint, DISARMED neutral, the
     guard in warn (a halt in down). */
  :global(:root) .badges :global(.badge) {
    gap: 3px;
    padding: 0 6px;
    border: none;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    color: var(--neutral-chip);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
    letter-spacing: 0;
    text-transform: uppercase;
  }
  :global(:root) .badges :global(.badge.red) {
    background: var(--down-bg);
    color: var(--down);
  }
  :global(:root) .badges :global(.badge.amber),
  :global(:root) .badges :global(.badge.accent) {
    background: var(--warn-bg);
    color: var(--warn);
  }
  :global(:root) .badges :global(.badge.green) {
    background: var(--accent);
    color: var(--accent-fg);
  }
  :global(:root) .word {
    color: var(--text-primary);
    font-size: var(--text-13);
  }
  :global(:root) .dot.ok {
    background: var(--up);
  }
  :global(:root) .dot.warn {
    background: var(--channel-2);
  }
  :global(:root) .dot.bad {
    background: var(--down);
  }
  /* The state as a chip: tinted in the state's hue, the dot in front. */
  :global(:root) .as-chip .state {
    gap: 5px;
    padding: 0 6px;
    border-radius: 5px;
    background: var(--neutral-chip-bg);
    font-family: var(--font-mono);
    font-size: var(--text-11);
    font-weight: var(--weight-medium);
    line-height: 19px;
  }
  :global(:root) .as-chip .state .word {
    color: inherit;
    font-size: inherit;
    font-weight: inherit;
  }
  :global(:root) .as-chip .state.on {
    background: color-mix(in srgb, var(--text-on-band-accent) 16%, transparent);
    color: var(--text-on-band-accent);
  }
  :global(:root) .as-chip .state.on .dot {
    background: currentColor;
  }
</style>
