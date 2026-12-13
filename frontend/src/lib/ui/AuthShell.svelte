<script>
  /**
   * Signed-out page frame (sign in, reset help, password change, setup, social callback).
   *
   * A brand panel on the left (logo, headline, punchline, a decorative equity
   * line that draws itself in a minimal frame, the self-hosted line) and the screen's own content in a column on the page ground.
   *
   * props: wide (the reset help: a 640px column anchored at the top instead of a 400px one
   * centered on the viewport).
   */
  import './auth-v2.css';
  import { t } from '$lib/i18n';
  import Icon from '$lib/ui/Icon.svelte';

  let { wide = false, children } = $props();

  // Decorative only (not an equity curve): fixed points on a 432 x 220 box, straight segments.
  const POINTS = [
    119.3, 113.9, 102.7, 105.4, 115.7, 114.4, 108.0, 95.9, 105.1, 115.1, 106.6, 100.2, 84.1, 73.0,
    72.0, 72.5, 46.8, 47.5, 52.7, 61.3, 58.4, 55.1, 56.3, 54.9, 50.4, 42.0, 29.9, 26.0, 40.5, 32.1,
    43.2, 42.8, 54.5, 52.5, 57.7, 53.7, 21.2, 19.7, 17.6, 27.8
  ];
  const W = 432;
  const H = 220;
  const step = W / (POINTS.length - 1);
  const line = POINTS.map((y, i) => `${(i * step).toFixed(1)},${y}`).join(' ');
  const area = `0,${H} ${line} ${W},${H}`;
  const last = POINTS[POINTS.length - 1];
  // Same points as a path: the leading dot rides it while the line draws.
  const tipPath = 'M' + POINTS.map((y, i) => `${(i * step).toFixed(1)} ${y}`).join(' L');
</script>

<div class="auth-shell" class:wide>
  <aside class="auth-brand">
    <div class="auth-brand-glow" aria-hidden="true"></div>
    <div class="auth-brand-inner">
      <div class="auth-logo">
        <span class="auth-logo-tile"><img src="/logo-light.svg" alt="" aria-hidden="true" /></span>
        <span class="auth-logo-name">OpenTraderWorld</span>
      </div>
      <div class="auth-brand-body">
        <p class="auth-headline">{$t('auth.brand.headline')}</p>
        <p class="auth-punchline">{$t('auth.brand.punchline')}</p>
        <div class="auth-chart" aria-hidden="true">
          <svg viewBox="-8 -8 {W + 16} {H + 16}">
            <defs>
              <clipPath id="auth-chart-reveal"><rect class="reveal" x="0" y="0" width={W} height={H} /></clipPath>
              <linearGradient id="auth-chart-fade" x1="0" y1="0" x2="0" y2="1">
                <stop class="fade-top" offset="0" />
                <stop class="fade-bottom" offset="1" />
              </linearGradient>
            </defs>
            <path class="frame" pathLength="1" d="M0 18 V0 H18 M{W - 18} 0 H{W} V18" />
            <line class="base" pathLength="1" x1="0" x2={W} y1={H} y2={H} />
            <g clip-path="url(#auth-chart-reveal)"><polygon class="fill" points={area} /></g>
            <polyline class="stroke" pathLength="1" points={line} />
            <circle class="halo" cx={W} cy={last} r="10" />
            <circle class="dot" r="3.5" style="offset-path: path('{tipPath}')" />
          </svg>
        </div>
      </div>
      <p class="auth-selfhosted"><Icon name="shield" size={13} strokeWidth={1.8} />{$t('auth.brand.selfHosted')}</p>
    </div>
  </aside>
  <main class="auth-main">
    {@render children?.()}
  </main>
</div>
