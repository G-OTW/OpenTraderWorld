// Static link check: every internal navigation target and static asset reference in src/
// (and app.html) must resolve to a route under src/routes or a file in static/.
// No browser, no build: regex extraction over source text, so a few dynamic forms are skipped
// on purpose (a target built entirely from a variable cannot be checked statically).
import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, existsSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = fileURLToPath(new URL('..', import.meta.url));
const srcDir = join(root, 'src');
const routesDir = join(srcDir, 'routes');
const staticDir = join(root, 'static');

// Known broken targets, kept here so the test passes today and still catches new ones.
// Format: 'path/relative/to/frontend:target'. Remove an entry once the link is fixed.
const KNOWN_BROKEN = new Set([
]);

function walk(dir, out = []) {
  for (const e of readdirSync(dir, { withFileTypes: true })) {
    const p = join(dir, e.name);
    if (e.isDirectory()) walk(p, out);
    else out.push(p);
  }
  return out;
}

// Route table: one entry per +page.* folder. Segment kinds: static, [param], [[opt]], [...rest].
function buildRoutes() {
  const routes = [];
  for (const f of walk(routesDir)) {
    if (!/\/\+page(@[^/]*)?\.svelte$/.test(f)) continue;
    const segs = relative(routesDir, f).split('/').slice(0, -1)
      .filter((s) => !/^\(.*\)$/.test(s)); // route groups do not appear in the URL
    routes.push(segs.map((s) => {
      if (/^\[\.\.\..+\]$/.test(s)) return { kind: 'rest' };
      if (/^\[\[.+\]\]$/.test(s)) return { kind: 'opt' };
      if (/^\[.+\]$/.test(s)) return { kind: 'param' };
      return { kind: 'static', value: s };
    }));
  }
  return routes;
}

function matchSegs(route, segs, i = 0, j = 0) {
  if (i === route.length) return j === segs.length;
  const r = route[i];
  if (r.kind === 'rest') return true;
  if (r.kind === 'opt') return matchSegs(route, segs, i + 1, j) || (j < segs.length && matchSegs(route, segs, i + 1, j + 1));
  if (j >= segs.length) return false;
  if (r.kind === 'param') return segs[j] !== '' && matchSegs(route, segs, i + 1, j + 1);
  const s = segs[j];
  const ok = s instanceof RegExp ? s.test(r.value) : s === r.value;
  return ok && matchSegs(route, segs, i + 1, j + 1);
}

const routes = buildRoutes();

// A target is a string whose interpolations are marked with \u0000.
function targetToSegs(raw) {
  let t = raw;
  const cut = t.search(/[?#]/);
  if (cut >= 0) t = t.slice(0, cut);
  t = t.replace(/\/+$/, '') || '/';
  if (t === '/') return [];
  return t.slice(1).split('/').map((s) => {
    if (!s.includes('\u0000')) return s;
    const re = s.split('\u0000').map((x) => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&')).join('.*');
    return new RegExp(`^${re}$`);
  });
}

function isRoute(raw) {
  const segs = targetToSegs(raw);
  if (segs.length === 0) return routes.some((r) => matchSegs(r, segs));
  return routes.some((r) => matchSegs(r, segs));
}

function isStatic(raw) {
  let t = raw.replace(/[?#].*$/, '');
  if (t.includes('\u0000')) return true; // dynamic asset name: not checkable
  t = decodeURIComponent(t);
  const p = join(staticDir, t);
  return p.startsWith(staticDir) && existsSync(p) && statSync(p).isFile();
}

const lineOf = (text, idx) => text.slice(0, idx).split('\n').length;

// Keys whose string value is a navigation target in this codebase.
const NAV_KEYS = 'href|to|route|base|redirect|redirectTo|url|link|home|target|path';

// Files whose `return '/x'` / `=> '/x'` literals are page links, not API paths.
const NAV_RETURN_FILES = new Set([
  'src/lib/modules/remindme/api.js',
  'src/lib/insights/insights.js',
  'src/lib/insights/InsightsPage.svelte',
  'src/lib/instruments/resolve.js'
]);

function extract(file, text) {
  const hits = []; // { idx, target, kind }
  const add = (idx, target, kind) => hits.push({ idx, target, kind });
  const isCss = file.endsWith('.css');
  const isHtml = file.endsWith('.html');

  if (!isCss) {
    // String literal bodies: '...' "..." `...` (template: interpolations marked).
    const lit = (body, isTpl) => (isTpl ? body.replace(/\$\{[^}]*\}/g, '\u0000') : body);
    const pats = [
      // href="/x" | href='/x' | href={'/x'} | href={"/x"} | href={`/x`} | href: '/x'
      [/\bhref\s*[=:]\s*\{?\s*(["'`])(\/[^"'`\n]*?)\1/g, 2, 'href'],
      // goto('/x'), goto(`/x`), goto('/x', {...})
      [/\bgoto\(\s*(["'`])(\/[^"'`\n]*?)\1/g, 2, 'goto'],
      // redirect(307, '/x')
      [/\bredirect\(\s*\d+\s*,\s*(["'`])(\/[^"'`\n]*?)\1/g, 2, 'redirect'],
      // location.href = '/x', location.assign('/x'), location.replace('/x')
      // openTab('/x'), navigate('/x')
      [/\b(?:openTab|navigate|navTo)\(\s*(["'`])(\/[^"'`\n]*?)\1/g, 2, 'openTab'],
      [/\blocation(?:\.href\s*=|\.assign\(|\.replace\()\s*(["'`])(\/[^"'`\n]*?)\1/g, 2, 'location'],
      // navigation fields in data objects (registry.js etc.)
      [new RegExp(`(?:^|[\\s{,])(?:${NAV_KEYS})\\s*:\\s*(["'\`])(\\/[^"'\`\\n]*?)\\1`, 'gm'), 2, 'field']
    ];
    if (NAV_RETURN_FILES.has(relative(root, file))) {
      pats.push([/\breturn\s+(?:[^;\n]*?\|\|\s*)?(["'`])(\/[^"'`\n]*?)\1/g, 2, 'return']);
      pats.push([/=>\s*(["'`])(\/[^"'`\n]*?)\1/g, 2, 'return']);
    }
    for (const [re, g, kind] of pats) {
      for (const m of text.matchAll(re)) {
        const isTpl = m[1] === '`';
        add(m.index, lit(m[g], isTpl), kind);
      }
    }
  }
  // Static assets
  for (const m of text.matchAll(/\burl\(\s*(["']?)(\/[^"')\s]+)\1\s*\)/g)) add(m.index, m[2], 'asset');
  if (!isCss) {
    for (const m of text.matchAll(/\b(?:src|srcset|poster)\s*=\s*\{?\s*(["'`])(\/[^"'`\n]*?)\1/g)) {
      add(m.index, m[1] === '`' ? m[2].replace(/\$\{[^}]*\}/g, '\u0000') : m[2], 'asset');
    }
  }
  if (isHtml) {
    for (const m of text.matchAll(/\b(?:href|src)\s*=\s*(["'])(%sveltekit\.assets%)?(\/[^"']*?)\1/g)) add(m.index, m[3], 'asset');
  }
  return hits;
}

const IGNORE = (t) =>
  !t.startsWith('/') ||
  t.startsWith('//') ||
  t === '/api' || t.startsWith('/api/') || t.startsWith('/api?') ||
  t.startsWith('/_app/') ||
  t.includes('\u0000') && t.indexOf('\u0000') === 1 && t.length === 2; // `/${x}`: nothing static to check

function collect() {
  const files = [...walk(srcDir), join(srcDir, 'app.html')]
    .filter((f) => /\.(svelte|js|mjs|css|html)$/.test(f) && !/\.test\.js$/.test(f) && !f.includes('/mocks/') && !f.includes('/test/'));
  const problems = [];
  let checked = 0;
  for (const f of [...new Set(files)]) {
    const text = readFileSync(f, 'utf8');
    const rel = relative(root, f);
    for (const h of extract(f, text)) {
      if (IGNORE(h.target)) continue;
      checked++;
      const ok = h.kind === 'asset' ? (isStatic(h.target) || isRoute(h.target)) : isRoute(h.target) || isStatic(h.target);
      if (ok) continue;
      const shown = h.target.replaceAll('\u0000', '${}');
      problems.push({ loc: `${rel}:${lineOf(text, h.idx)}`, rel, target: shown, kind: h.kind });
    }
  }
  return { problems, checked };
}

const { problems, checked } = collect();

test('detector: matching and extraction', () => {
  assert.ok(isRoute('/'));
  assert.ok(isRoute('/settings#connectors'));
  assert.ok(isRoute('/robots/abc?x=1'));
  assert.ok(isRoute('/robots/\u0000'));
  assert.ok(isRoute('/automator/runs/\u0000/'));
  assert.ok(!isRoute('/nope'));
  assert.ok(!isRoute('/robots/a/b/c'));
  assert.ok(!isRoute('/documents/\u0000'));
  assert.ok(!isStatic('/fonts/missing.woff2'));
  assert.ok(isStatic('/fonts/InterVariable.woff2'));
  const t = (src, file = 'x.svelte') => extract(file, src).map((h) => h.target.replaceAll('\u0000', '${}'));
  assert.deepEqual(t('<a href="/a">'), ['/a']);
  assert.deepEqual(t("<a href={'/a'}>"), ['/a']);
  assert.deepEqual(t('<a href={`/a/${id}/b`}>'), ['/a/${}/b']);
  assert.deepEqual(t("goto('/a?x=1')"), ['/a?x=1']);
  assert.deepEqual(t("redirect(307, '/a#b')", 'x.js'), ['/a#b']);
  assert.deepEqual(t("{ base: '/a' }", 'x.js'), ['/a']);
  assert.deepEqual(t('a { background: url("/img/x.png") }', 'x.css'), ['/img/x.png']);
  assert.deepEqual(t('<img src="/x.svg">'), ['/x.svg']);
  assert.deepEqual(t('<a href="https://e.com/a">'), []);
  assert.deepEqual(t('<a href="#a">'), []);
});

test('route table is not empty', () => {
  assert.ok(routes.length > 30, `found ${routes.length} routes`);
  assert.ok(checked > 100, `only ${checked} targets checked: extractor broken?`);
});

test('every internal link and static asset resolves', () => {
  const fresh = problems.filter((p) => !KNOWN_BROKEN.has(`${p.rel}:${p.target}`));
  assert.deepEqual(
    fresh.map((p) => `${p.loc}  ${p.kind}  ${p.target}`),
    [],
    'Broken internal links (fix the link, or add file:target to KNOWN_BROKEN with a comment)'
  );
});

test('KNOWN_BROKEN has no stale entries', () => {
  const live = new Set(problems.map((p) => `${p.rel}:${p.target}`));
  const stale = [...KNOWN_BROKEN].filter((k) => !live.has(k));
  assert.deepEqual(stale, [], 'These KNOWN_BROKEN entries now resolve: remove them');
});
