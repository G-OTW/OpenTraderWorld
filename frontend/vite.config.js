import adapter from '@sveltejs/adapter-static';
import { sveltekit } from '@sveltejs/kit/vite';
import { defineConfig } from 'vite';
import clayglNoEval from './vite/claygl-no-eval.js';

// Vitest projects (`npm test`). Loaded lazily so `vite build` and `vite dev` never import
// the test tooling. `unit`: jsdom + Testing Library, `src/**/*.test.js`. `browser`: real
// Chromium through Playwright, `src/**/*.browser.test.js` (charts, canvas, layout). The
// node:test suite under tests/ is separate (`npm run test:widgets`) and not picked up here.
async function testConfig() {
  if (!process.env.VITEST) return undefined;
  const { svelteTesting } = await import('@testing-library/svelte/vite');
  const { playwright } = await import('@vitest/browser-playwright');
  const { fileURLToPath } = await import('node:url');
  // The jsdom project resolves with the `browser` condition, under which MSW 3 maps its Node
  // interceptors to null. Inline msw and point those imports at their Node builds.
  const mswNodeAlias = ['ClientRequest', 'XMLHttpRequest', 'fetch', 'WebSocket'].map((sub) => ({
    find: new RegExp(`^@mswjs/interceptors/${sub}$`),
    replacement: fileURLToPath(import.meta.resolve(`@mswjs/interceptors/${sub}`))
  }));
  return {
    // Failure screenshots and attachments stay under node_modules (already ignored by git).
    attachmentsDir: 'node_modules/.cache/vitest-attachments',
    projects: [
      {
        extends: true,
        plugins: [svelteTesting()],
        resolve: { alias: mswNodeAlias },
        test: {
          server: { deps: { inline: ['msw'] } },
          name: 'unit',
          environment: 'jsdom',
          include: ['src/**/*.test.js'],
          exclude: ['src/**/*.browser.test.js'],
          setupFiles: ['src/test/setup-unit.js'],
          // Fixed zone so date output never depends on the machine running the suite.
          env: { TZ: 'UTC' }
        }
      },
      {
        extends: true,
        test: {
          name: 'browser',
          include: ['src/**/*.browser.test.js'],
          setupFiles: ['src/test/setup-browser.js'],
          browser: {
            enabled: true,
            headless: true,
            provider: playwright({ contextOptions: { locale: 'en-US', timezoneId: 'UTC' } }),
            instances: [{ browser: 'chromium' }],
            viewport: { width: 1000, height: 700 }
          }
        }
      }
    ]
  };
}

/** @type {import('@sveltejs/kit').Config} */
const kit = {
  // SvelteKit 3 deprecates `$lib` in favour of `#lib`; the alias keeps the existing imports.
  alias: { '$lib': 'src/lib' },
  // Build to static assets served by Caddy (M6: dashboard is the client surface).
  adapter: adapter({
    pages: 'build',
    assets: 'build',
    fallback: 'index.html',
    precompress: false,
    strict: true
  }),

  // Content-Security-Policy, emitted as a <meta> tag in the built index.html.
  //
  // It lives here rather than only in the Caddyfile because SvelteKit injects one inline
  // <script> of its own, whose content changes with every build. In `hash` mode SvelteKit
  // computes that hash at build time and writes it into the policy; a hand-written header
  // could not keep up. Our own pre-paint script was moved to static/prepaint.js for the
  // same reason ('self' covers it, no hash to maintain).
  //
  // Almost everything the app needs is same-origin: fonts are bundled under /fonts and
  // thumbnails are proxied through /api/files/{id}. The only exception is the TradingView
  // embed used by the economic calendar, whose loader and iframe are listed below. Before
  // adding a host here, check whether the asset can be served locally instead.
  csp: {
    mode: 'hash',
    directives: {
      'default-src': ['self'],
      // TradingView's embed loader (economic calendar) is served from their CDN and
      // cannot be self-hosted: the script builds a signed widget URL at runtime.
      'script-src': ['self', 'https://s3.tradingview.com'],
      // Svelte components carry inline style attributes; style-src-attr cannot be
      // hashed. Inline *styles* are not an XSS primitive the way inline scripts are:
      // script-src above is what stops injected code from running.
      'style-src': ['self', 'unsafe-inline'],
      // data: for inline SVG/PNG payloads, blob: for canvases the chart exports.
      'img-src': ['self', 'data:', 'blob:'],
      // data: for FullCalendar's icon font (the calendar's arrows), which its stylesheet
      // ships inline. A font cannot run code, so this opens nothing script-src closes.
      'font-src': ['self', 'data:'],
      // XHR, SSE and WebSocket all go to this origin only.
      'connect-src': ['self'],
      // The mail reader renders a message in a sandboxed srcdoc iframe, which inherits
      // this policy. The TradingView economic-calendar widget injects an iframe from
      // their widget origin. blob: for the Lab's PDF viewer, which frames a PDF piece from a
      // blob URL it builds itself with the type forced to application/pdf.
      'frame-src': ['self', 'blob:', 'https://www.tradingview-widget.com', 'https://s.tradingview.com'],
      'media-src': ['self', 'blob:'],
      'object-src': ['none'],
      'base-uri': ['none'],
      'form-action': ['self'],
      'frame-ancestors': ['none']
    }
  }
};

export default defineConfig(async () => ({
  test: await testConfig(),
  plugins: [clayglNoEval(), sveltekit(kit)],
  // Pre-bundled deps skip plugin transforms: keep the 3D stack out so the dev server
  // gets the same eval-free claygl as the build.
  optimizeDeps: { exclude: ['echarts-gl', 'claygl'] },
  // The script engine worker imports its WASM glue as a module.
  worker: { format: 'es' },
  // echarts (~1.1 MB) is one chunk, loaded only by the chart pages. The limit sits just
  // above it so a new oversized chunk still warns.
  build: { chunkSizeWarningLimit: 1200 },
  server: {
    host: true,
    port: 5173
  }
}));
