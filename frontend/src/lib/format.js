/**
 * The one place numbers, money, percentages, dates and byte sizes become text.
 *
 * Before this module there were seven fmtMoney, five fmtPct, four fmtDate and two
 * fmtBytes, and they disagreed on output — not just on style:
 *
 *   - fmtPct(0.05) meant "0.05%" in journal and "5.00%" in quant. Same name, 100x apart.
 *   - The null sentinel was — (U+2014) in journal and – (U+2013) in quant.
 *   - fmtMoney(-1234.5) put the minus inside the symbol ("$-1,234.50") in portfolios
 *     and outside it ("-$1,234.50") in journal.
 *   - fmtBytes(null) was "—" in settings and "0 B" in histdata; histdata capped at GB,
 *     so 5 TB read as "5120.0 GB".
 *
 * Rules that hold everywhere below:
 *
 *   NULL   A value that does not exist renders EM_DASH. One glyph, app-wide.
 *   MINUS  Negative numbers use U+2212 MINUS, never U+002D HYPHEN. In a tabular
 *          font U+2212 is cut to the digit advance width and lines up under the
 *          "+" of the rows above it; the hyphen is narrower and makes the column
 *          ragged. Intl emits the hyphen even with signDisplay:'always', so every
 *          Intl result is post-processed. (journal's fmtSignedMoney carried a
 *          comment claiming Intl gives U+2212. It does not — that was the bug.)
 *   UNIT   Percentages come in two incompatible units and no function can infer
 *          which it was handed. `fmtPct` takes percent (5 -> "5.00%");
 *          `fmtRatioPct` takes a fraction (0.05 -> "5.00%"). The unit lives in
 *          the name so a call site cannot silently be off by 100x.
 *   LOCALE Dates format in the language the user picked *in the app* (`intlLocale`,
 *          mirrored from the i18n store) — the browser's locale is not it, and
 *          "Sep 5, 2026" rendering as "5 sept. 2026" inside an English UI was the
 *          bug. Numbers/money still follow the browser locale (separators are a
 *          regional habit, not a UI language). Never pin a literal locale.
 *   ZONE   An instant is drawn in the timezone picked in Settings (`tz`), as the
 *          charts are; a calendar day (a date-only string) stays the day it names.
 *          Chinese reads the time on the 24-hour clock.
 */
import { derived } from 'svelte/store';
import { locale, LOCALES, t as tr } from '$lib/i18n';
import { tz } from '$lib/tz.svelte.js';

/**
 * Active UI language as a BCP-47 tag, kept in sync with the i18n store. This module is
 * not a component, so it subscribes once at import rather than reading `$locale`.
 */
let intlLocale = 'en';
locale.subscribe((code) => {
  intlLocale = LOCALES.find((l) => l.code === code)?.html ?? code;
});

/** The one "no value" glyph. U+2014. */
export const EM_DASH = '—';

/** U+002D HYPHEN -> U+2212 MINUS. Intl emits the hyphen; a tabular column wants the minus. */
const trueMinus = (s) => s.replace(/-/g, '−');

const isNil = (n) => n === null || n === undefined || (typeof n === 'number' && Number.isNaN(n));

/* ------------------------------------------------------------------ money -- */

/**
 * Short symbols for the currencies this app actually deals in. Anything outside this
 * table is delegated to Intl, which prints the ISO code as its own symbol
 * ("SEK 1,234.50") — it never drops the currency.
 *
 * CNY is "CN¥", not "¥": Intl disambiguates it from the yen, and so must we. The
 * previous hand-rolled table mapped both to "¥", making a CNY total unreadable as
 * anything but yen.
 *
 * A word-like symbol takes a non-breaking space before the digits ("CHF 1,234.50"),
 * exactly as Intl does; a single-glyph symbol must not ("$1,234.50"). U+00A0 rather
 * than a plain space so the amount can never wrap away from its currency.
 */
const SYMBOLS = {
  USD: '$',
  EUR: '€',
  GBP: '£',
  JPY: '¥',
  CHF: 'CHF ',
  CAD: 'C$',
  AUD: 'A$',
  CNY: 'CN¥',
  // Crypto quote and settlement currencies. A stablecoin is not the dollar it tracks, so it
  // keeps its own code; the code is word-like, hence the U+00A0 as for CHF.
  USDT: 'USDT\u00a0',
  USDC: 'USDC\u00a0',
  BTC: '₿',
  ETH: 'Ξ'
};

/**
 * Minor-unit digits of the crypto currencies above, which ISO 4217 does not know: a
 * stablecoin counts cents like the dollar it tracks, bitcoin counts satoshis.
 */
const CRYPTO_DIGITS = { USDT: 2, USDC: 2, BTC: 8, ETH: 6 };

/**
 * Minor-unit digits for a currency, straight from Intl's ISO 4217 data.
 *
 * Not a second table to maintain: JPY and KRW have no minor unit (0 digits), BHD has
 * three. Hardcoding `digits = 2` invented a half-yen that does not exist.
 */
function currencyDigits(ccy) {
  if (ccy in CRYPTO_DIGITS) return CRYPTO_DIGITS[ccy];
  try {
    return new Intl.NumberFormat(undefined, { style: 'currency', currency: ccy }).resolvedOptions()
      .minimumFractionDigits;
  } catch {
    return 2; // ccy was empty/null — the only input Intl rejects outright
  }
}

/** Format via Intl, for currencies outside SYMBOLS. */
function intlMoney(n, ccy, signed, digits = 2) {
  try {
    return trueMinus(
      n.toLocaleString(undefined, {
        style: 'currency',
        currency: ccy,
        ...(signed ? { signDisplay: 'always' } : {})
      })
    );
  } catch {
    // No usable ISO code. A backtest has none at all: show the number rather than nothing.
    // A code Intl refuses (a four-letter coin such as "DOGE") is still the currency, so
    // it is written before the amount instead of being dropped.
    const num = trueMinus(
      n.toLocaleString(undefined, {
        minimumFractionDigits: digits,
        maximumFractionDigits: digits,
        ...(signed ? { signDisplay: 'always' } : {})
      })
    );
    return typeof ccy === 'string' && ccy.trim() ? `${ccy.trim()}\u00a0${num}` : num;
  }
}

/**
 * Money. `digits` overrides the currency's natural minor unit — pass it only when a
 * column genuinely needs more precision (a unit price), never to force 2 on JPY.
 *
 *   fmtMoney(1234.5, 'USD') -> "$1,234.50"
 *   fmtMoney(1234.5, 'JPY') -> "¥1,235"
 *   fmtMoney(1234.5, 'SEK') -> "SEK 1,234.50"
 *   fmtMoney(-1234.5)       -> "−$1,234.50"   (sign outside the symbol, U+2212)
 */
export function fmtMoney(n, ccy = 'USD', digits) {
  if (isNil(n)) return EM_DASH;
  const sym = SYMBOLS[ccy];
  if (!sym) return intlMoney(n, ccy, false, digits);
  const d = digits ?? currencyDigits(ccy);
  const abs = Math.abs(n).toLocaleString(undefined, {
    minimumFractionDigits: d,
    maximumFractionDigits: d
  });
  return `${n < 0 ? '−' : ''}${sym}${abs}`;
}

/**
 * Money carrying PnL semantics — the sign is always printed, never implied by color.
 *
 * Red/green alone does not communicate gain vs loss: roughly 1 in 12 men cannot
 * separate the two hues, and the distinction survives neither a greyscale print nor
 * a screen reader. So the sign goes in the text, and it leads the symbol:
 * "−$1,234.50", not "$−1,234.50".
 */
export function fmtSignedMoney(n, ccy = 'USD', digits) {
  if (isNil(n)) return EM_DASH;
  const sym = SYMBOLS[ccy];
  if (!sym) return intlMoney(n, ccy, true, digits);
  const d = digits ?? currencyDigits(ccy);
  const abs = Math.abs(n).toLocaleString(undefined, {
    minimumFractionDigits: d,
    maximumFractionDigits: d
  });
  return `${n < 0 ? '−' : '+'}${sym}${abs}`;
}

/**
 * Compact money for cramped cells: $263.1B, $172M. Always USD-symboled — the callers
 * (market-cap columns) are USD by construction.
 */
export function fmtCompactMoney(n, fallback) {
  if (isNil(n)) return fallback ?? EM_DASH;
  const abs = Math.abs(n);
  const sign = n < 0 ? '−' : '';
  if (abs >= 1e9) return `${sign}$${(abs / 1e9).toFixed(1)}B`;
  if (abs >= 1e6) return `${sign}$${(abs / 1e6).toFixed(0)}M`;
  if (abs >= 1e3) return `${sign}$${(abs / 1e3).toFixed(0)}K`;
  return `${sign}$${abs.toFixed(0)}`;
}

/**
 * Compact money in the caller's own currency, for a cramped chart axis: €260K, ¥1.2M,
 * CHF 4K. fmtCompactMoney is USD by construction; an axis under a EUR series needs the
 * series' currency or it states the wrong one.
 */
export function fmtCompactValue(n, ccy = 'USD') {
  if (isNil(n)) return EM_DASH;
  const sym = SYMBOLS[ccy] ?? `${ccy}\u00a0`;
  const abs = Math.abs(n);
  const sign = n < 0 ? '−' : '';
  const mag =
    abs >= 1e9
      ? `${(abs / 1e9).toFixed(1)}B`
      : abs >= 1e6
        ? `${(abs / 1e6).toFixed(abs >= 1e7 ? 0 : 1)}M`
        : abs >= 1e3
          ? `${(abs / 1e3).toFixed(abs >= 1e4 ? 0 : 1)}K`
          : abs.toFixed(abs >= 100 || abs === 0 ? 0 : 2);
  return `${sign}${sym}${mag}`;
}

/* -------------------------------------------------------------- percentages -- */

/**
 * The digits of a percentage. Through Intl, not toFixed: Intl rounds the shortest decimal
 * form of the number (2.675 -> 2.68, as money does) where toFixed rounds the binary value
 * (2.67), and it follows the browser locale (5,00 in fr-FR). No grouping, as before.
 */
const pctDigits = (n, digits) =>
  trueMinus(
    n.toLocaleString(undefined, {
      minimumFractionDigits: digits,
      maximumFractionDigits: digits,
      useGrouping: false
    })
  );

/** Percent in, percent out. fmtPct(5) -> "5.00%". */
export function fmtPct(n, digits = 2) {
  if (isNil(n)) return EM_DASH;
  return `${pctDigits(n, digits)}%`;
}

/**
 * Fraction in, percent out. fmtRatioPct(0.05) -> "5.00%".
 * Separate from fmtPct because no function can tell 5% from 500% by looking at the
 * number, and getting it wrong is a silent 100x error on screen.
 */
export function fmtRatioPct(n, digits = 2) {
  if (isNil(n)) return EM_DASH;
  return `${pctDigits(n * 100, digits)}%`;
}

/** Percent with an explicit sign, for a PnL column. Same U+2212 reasoning as money. */
export function fmtSignedPct(n, digits = 2) {
  if (isNil(n)) return EM_DASH;
  return `${n < 0 ? '−' : '+'}${pctDigits(Math.abs(n), digits)}%`;
}

/* ------------------------------------------------------------------ numbers -- */

/** Plain number, thousands-separated, at most `digits` decimals. */
export function fmtNum(n, digits = 2) {
  if (isNil(n)) return EM_DASH;
  return trueMinus(Number(n).toLocaleString(undefined, { maximumFractionDigits: digits }));
}

/** Number with a fixed number of decimals (a price column that must not ragged-align). */
export function fmtFixed(n, digits = 2) {
  if (isNil(n)) return EM_DASH;
  return trueMinus(
    Number(n).toLocaleString(undefined, {
      minimumFractionDigits: digits,
      maximumFractionDigits: digits
    })
  );
}

/**
 * Byte size. Runs to TB — the old histdata copy stopped at GB, so a 5 TB dataset
 * displayed as "5120.0 GB". Distinguishes 0 (a real size) from null (no value).
 */
export function fmtBytes(n) {
  if (isNil(n)) return EM_DASH;
  const units = ['B', 'KB', 'MB', 'GB', 'TB', 'PB'];
  let i = 0;
  let v = Math.abs(n);
  while (v >= 1024 && i < units.length - 1) {
    v /= 1024;
    i++;
  }
  // Whole bytes, and anything ≥100, read better without a decimal.
  const s = v >= 100 || i === 0 ? Math.round(v) : v.toFixed(1);
  return `${n < 0 ? '−' : ''}${s} ${units[i]}`;
}

/** Token counts, compact: 940 → "940", 12_400 → "12.4k", 3_120_000 → "3.1M".
 *  Decimal thousands, not binary: a token is a count, not a size. */
export function fmtTokens(n) {
  if (isNil(n)) return EM_DASH;
  const v = Math.abs(n);
  const sign = n < 0 ? '−' : '';
  if (v >= 1e6) return `${sign}${(v / 1e6).toFixed(v >= 1e7 ? 0 : 1)}M`;
  if (v >= 1000) return `${sign}${(v / 1000).toFixed(v >= 10_000 ? 0 : 1)}k`;
  return `${sign}${Math.round(v)}`;
}

/* -------------------------------------------------------------------- dates -- */

const DATE_ONLY = /^\d{4}-\d{2}-\d{2}$/;

/** A date-only "YYYY-MM-DD" string is midnight *local*, not UTC. Parse it as such. */
const parseDate = (v) => {
  if (v instanceof Date) return v;
  if (typeof v !== 'string') return new Date(v);
  return new Date(DATE_ONLY.test(v) ? `${v}T00:00:00` : v);
};

const valid = (d) => d instanceof Date && !Number.isNaN(d.getTime());

/**
 * The zone a value is drawn in. An instant (an ISO string carrying a time, or epoch ms) is
 * drawn in the zone picked in Settings (`tz`), the one the charts use, so a table row and
 * a chart axis show one clock. A date-only string, or a Date the caller built, names a
 * calendar day: it stays that day, in local time, whatever the zone.
 */
const zoneOf = (v) =>
  typeof v === 'number' || (typeof v === 'string' && !DATE_ONLY.test(v)) ? { timeZone: tz.value } : {};

/** Clock convention: Chinese reads time on the 24-hour clock; other languages keep theirs. */
const clockOf = () => (/^zh/i.test(intlLocale) ? { hourCycle: 'h23' } : {});

/** "YYYY-MM-DD" of `d` as seen in `zone` (`{}` is local time). */
function dayIn(d, zone) {
  const p = {};
  for (const part of new Intl.DateTimeFormat('en-CA', { ...zone, year: 'numeric', month: '2-digit', day: '2-digit' }).formatToParts(d)) {
    p[part.type] = part.value;
  }
  return `${p.year}-${p.month}-${p.day}`;
}

/** "Mar 14, 2026". Accepts a Date, an ISO instant, or a "YYYY-MM-DD" date. */
export function fmtDate(v) {
  if (!v) return EM_DASH;
  const d = parseDate(v);
  if (!valid(d)) return EM_DASH;
  return d.toLocaleDateString(intlLocale, { ...zoneOf(v), month: 'short', day: 'numeric', year: 'numeric' });
}

/** "Mar 14, 2026, 8:30 AM". */
export function fmtDateTime(v) {
  if (!v) return EM_DASH;
  const d = parseDate(v);
  if (!valid(d)) return EM_DASH;
  return d.toLocaleString(intlLocale, {
    ...zoneOf(v),
    ...clockOf(),
    month: 'short',
    day: 'numeric',
    year: 'numeric',
    hour: 'numeric',
    minute: '2-digit'
  });
}

/** "14 Mar" for a day heading in a dated list; the year is added only when it is not this one. */
export function fmtDay(v) {
  if (!v) return EM_DASH;
  const d = parseDate(v);
  if (!valid(d)) return EM_DASH;
  const zone = zoneOf(v);
  const thisYear = dayIn(d, zone).slice(0, 4) === dayIn(new Date(), zone).slice(0, 4);
  return d.toLocaleDateString(intlLocale, { ...zone, day: 'numeric', month: 'short', ...(thisYear ? {} : { year: 'numeric' }) });
}

/** "November" for a month heading in a dated list; the year is added only when it is not this one. */
export function fmtMonthName(v) {
  if (!v) return EM_DASH;
  const d = parseDate(v);
  if (!valid(d)) return EM_DASH;
  const zone = zoneOf(v);
  const thisYear = dayIn(d, zone).slice(0, 4) === dayIn(new Date(), zone).slice(0, 4);
  return d.toLocaleDateString(intlLocale, { ...zone, month: 'long', ...(thisYear ? {} : { year: 'numeric' }) });
}

/** "8:30 AM". */
export function fmtTime(v) {
  if (!v) return EM_DASH;
  const d = parseDate(v);
  if (!valid(d)) return EM_DASH;
  return d.toLocaleTimeString(intlLocale, { ...zoneOf(v), ...clockOf(), hour: 'numeric', minute: '2-digit' });
}

/** "Mar 2026", for a chart's month axis. */
export function fmtMonth(v) {
  if (!v) return EM_DASH;
  const d = parseDate(v);
  if (!valid(d)) return EM_DASH;
  return d.toLocaleDateString(intlLocale, { ...zoneOf(v), month: 'short', year: '2-digit' });
}

/**
 * A Date -> "YYYY-MM-DD" in the *local* timezone, for use as a storage/lookup key.
 *
 * `toISOString().slice(0,10)` converts to UTC first, and is wrong in both directions:
 * west of Greenwich at a late local hour it returns tomorrow (Los Angeles, 23:30 on
 * the 14th -> "2026-03-15"), east of it at an early hour it returns yesterday (Tokyo,
 * 02:00 on the 14th -> "2026-03-13"). The dashboard widgets ask for *today's* key, so
 * either slip shows the wrong day's data.
 *
 * Two of them dodged this with `toLocaleDateString('en-CA')` — correct, but only
 * because that locale happens to order its parts as ISO does. This reads the local
 * parts directly and does not depend on a locale at all.
 */
export function dateKey(v = new Date()) {
  const d = parseDate(v);
  if (!valid(d)) return '';
  const p = (x) => String(x).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}`;
}

/** Seconds -> "H:MM:SS". */
export function fmtDuration(totalSeconds) {
  const s = Math.max(0, Math.floor(totalSeconds ?? 0));
  const h = Math.floor(s / 3600);
  const m = Math.floor((s % 3600) / 60);
  return `${h}:${String(m).padStart(2, '0')}:${String(s % 60).padStart(2, '0')}`;
}

/**
 * Relative time, as an i18n key plus its parameters — never as an assembled string.
 *
 * Returning text would force this module to own translations. Instead it returns
 * { key, params } and the caller runs it through $t, so "3m ago" localizes with the
 * rest of the page. Keys live under `common.time.*`.
 *
 *   const r = relativeTime(iso);   ->   {$t(r.key, r.params)}
 */
export function relativeTime(v) {
  const d = parseDate(v);
  if (!valid(d)) return { key: 'common.time.justNow', params: {} };
  const secs = Math.max(0, (Date.now() - d.getTime()) / 1000);
  if (secs < 60) return { key: 'common.time.justNow', params: {} };
  const mins = Math.floor(secs / 60);
  if (mins < 60) return { key: 'common.time.minsAgo', params: { mins } };
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return { key: 'common.time.hoursAgo', params: { hrs } };
  const days = Math.floor(hrs / 24);
  return { key: 'common.time.daysAgo', params: { days } };
}

/**
 * Compact age for a list column: "5m", "3h", "2d", "3w", "4mo", "1y", as an i18n key plus
 * params under `common.time.short.*`. `now` is a parameter so a caller that ticks a clock
 * re-renders as time passes.
 */
export function shortAge(v, now = Date.now()) {
  const d = parseDate(v);
  if (!valid(d)) return { key: 'common.time.short.now', params: {} };
  const mins = Math.floor(Math.max(0, now - d.getTime()) / 60000);
  if (mins < 1) return { key: 'common.time.short.now', params: {} };
  if (mins < 60) return { key: 'common.time.short.min', params: { n: mins } };
  const hrs = Math.floor(mins / 60);
  if (hrs < 24) return { key: 'common.time.short.hour', params: { n: hrs } };
  const days = Math.floor(hrs / 24);
  if (days < 7) return { key: 'common.time.short.day', params: { n: days } };
  if (days < 30) return { key: 'common.time.short.week', params: { n: Math.floor(days / 7) } };
  if (days < 365) return { key: 'common.time.short.month', params: { n: Math.floor(days / 30) } };
  return { key: 'common.time.short.year', params: { n: Math.floor(days / 365) } };
}

/** `{$age(iso, now)}` -> "3h": the rendered form of [`shortAge`]. */
export const age = derived(tr, ($t) => (v, now) => {
  const r = shortAge(v, now);
  return $t(r.key, r.params);
});

/** Chat stamp: "14:32" today, "Mar 14, 14:32" earlier this year, with the year before that. */
export function fmtStamp(v, now = new Date()) {
  if (!v) return '';
  const d = parseDate(v);
  if (!valid(d)) return '';
  const zone = zoneOf(v);
  const time = d.toLocaleTimeString(intlLocale, { ...zone, ...clockOf(), hour: 'numeric', minute: '2-digit' });
  const day = dayIn(d, zone);
  const today = dayIn(parseDate(now), zone);
  if (day === today) return time;
  const opts = { ...zone, month: 'short', day: 'numeric' };
  if (day.slice(0, 4) !== today.slice(0, 4)) opts.year = 'numeric';
  return `${d.toLocaleDateString(intlLocale, opts)}, ${time}`;
}

/**
 * Localized relative time, ready to render: `{$ago(iso)}` -> "3m ago".
 *
 * `relativeTime()` deliberately returns { key, params } instead of text, so that the
 * format helpers stay free of translations. Rendering that object directly prints
 * "[object Object]", which is exactly what a dozen call sites did; this store is the
 * one-step form they should have been using.
 */
export const ago = derived(tr, ($t) => (v) => {
  const r = relativeTime(v);
  return $t(r.key, r.params);
});
