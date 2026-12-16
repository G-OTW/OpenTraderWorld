import { test } from 'node:test';
import assert from 'node:assert/strict';
import { readdirSync, readFileSync, statSync } from 'node:fs';
import { join, relative, extname } from 'node:path';
import { fileURLToPath } from 'node:url';

// An undefined var(--x) with no fallback silently drops the whole declaration.
// This test statically finds such names across frontend/src (plus app.html).

const ROOT = fileURLToPath(new URL('..', import.meta.url));
const SRC = join(ROOT, 'src');
const EXTS = new Set(['.css', '.svelte', '.js', '.html']);

// Real undefined vars found when this test was written. App code is not fixed
// here on purpose: each entry is "name": "why / where". Remove the entry when
// the app code is fixed, add nothing new without a reason.
const KNOWN_UNDEFINED = {
  // (filled from the first run)
};

function walk(dir, out = []) {
  for (const name of readdirSync(dir)) {
    if (name === 'node_modules' || name.startsWith('.')) continue;
    const p = join(dir, name);
    if (statSync(p).isDirectory()) walk(p, out);
    else if (EXTS.has(extname(p))) out.push(p);
  }
  return out;
}

// Blank out comments but keep newlines so line numbers stay exact.
function stripComments(text, ext) {
  const blank = (m) => m.replace(/[^\n]/g, ' ');
  let t = text.replace(/\/\*[\s\S]*?\*\//g, blank);
  if (ext === '.svelte' || ext === '.html') t = t.replace(/<!--[\s\S]*?-->/g, blank);
  if (ext === '.js' || ext === '.svelte') t = t.replace(/(^|[^:'"`\\])\/\/[^\n]*/g, (m, p) => p + blank(m.slice(p.length)));
  return t;
}

const files = [...walk(SRC), join(ROOT, 'src', 'app.html')];
const defined = new Set();
const used = []; // { name, file, line }

const NAME = '--[A-Za-z0-9_-]+';
const DEF_PATTERNS = [
  // CSS declaration, style="--x: ..." attribute, object key '--x': v, @property --x
  new RegExp(`(${NAME})['"]?\\s*:`, 'g'),
  // style:--x={...} directive
  new RegExp(`style:(${NAME})`, 'g'),
  // el.style.setProperty('--x', ...)
  new RegExp(`setProperty\\(\\s*['"\`](${NAME})['"\`]`, 'g'),
  new RegExp(`@property\\s+(${NAME})`, 'g')
];
// var(--x) with nothing after the name: no fallback. Names built from
// ${...} interpolation (dynamic) never match: the regex needs a plain name.
const USE = new RegExp(`var\\(\\s*(${NAME})\\s*\\)`, 'g');

for (const file of files) {
  const raw = readFileSync(file, 'utf8');
  const text = stripComments(raw, extname(file));
  for (const re of DEF_PATTERNS) {
    for (const m of text.matchAll(re)) defined.add(m[1]);
  }
  for (const m of text.matchAll(USE)) {
    const line = text.slice(0, m.index).split('\n').length;
    used.push({ name: m[1], file: relative(ROOT, file), line });
  }
}

test('collector sanity: finds definitions and usages', () => {
  assert.ok(defined.size > 100, `only ${defined.size} definitions found`);
  assert.ok(used.length > 100, `only ${used.length} usages found`);
  assert.ok(defined.has('--space-1'));
  assert.ok(defined.has('--space-8'));
});

test('--space-7 does not exist and must not be used', () => {
  assert.ok(!defined.has('--space-7'), '--space-7 is defined somewhere, spacing tokens are 1-6 and 8');
  const hits = used.filter((u) => u.name === '--space-7').map((u) => `${u.file}:${u.line}`);
  assert.deepEqual(hits, [], `--space-7 used:\n${hits.join('\n')}`);
});

test('every var(--x) without fallback refers to a defined custom property', () => {
  const bad = used.filter((u) => !defined.has(u.name) && !(u.name in KNOWN_UNDEFINED));
  const lines = bad.map((u) => `${u.file}:${u.line}  ${u.name}`);
  assert.deepEqual(lines, [], `undefined custom properties used without fallback:\n${lines.join('\n')}`);
});

test('KNOWN_UNDEFINED has no stale entries', () => {
  const stale = Object.keys(KNOWN_UNDEFINED).filter(
    (n) => defined.has(n) || !used.some((u) => u.name === n)
  );
  assert.deepEqual(stale, [], `remove from KNOWN_UNDEFINED: ${stale.join(', ')}`);
});
