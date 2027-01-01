//! The built-ins added after the first catalog (Ichimoku, session VWAP, pivots, Squeeze,
//! WaveTrend, the Bill Williams and Elder sets, ...). A 1:1 twin of the browser's
//! `frontend/src/lib/indicators/studyMath.js`, which the chart draws from: **any change here
//! must be mirrored there**, and `scripts/indicator-parity/` checks the two agree.
//!
//! The math is hole-aware: a `None` in gives a `None` out, and an average seeds again after a
//! gap. Every value kept is finite. Nothing here reads a bar after the one it answers for.

pub type S = Vec<Option<f64>>;

fn fin(x: f64) -> Option<f64> {
    x.is_finite().then_some(x)
}

/// A raw series as an Option one (a non-finite value is a hole).
pub fn some(a: &[f64]) -> S {
    a.iter().map(|x| fin(*x)).collect()
}

fn map(a: &[Option<f64>], f: impl Fn(f64) -> f64) -> S {
    a.iter().map(|x| x.and_then(|x| fin(f(x)))).collect()
}

fn zip(a: &[Option<f64>], b: &[Option<f64>], f: impl Fn(f64, f64) -> Option<f64>) -> S {
    a.iter()
        .zip(b)
        .map(|(x, y)| match (x, y) {
            (Some(x), Some(y)) => f(*x, *y).and_then(fin),
            _ => None,
        })
        .collect()
}

fn at(src: &[Option<f64>], i: usize) -> f64 {
    src[i].unwrap_or(0.0)
}

// ── Building blocks ──────────────────────────────────────────────────────────────

/// `f(i)` on every bar that closes a full window of `len` defined values, `None` elsewhere.
fn win(src: &[Option<f64>], len: usize, f: impl Fn(usize) -> f64) -> S {
    let mut out = vec![None; src.len()];
    if len == 0 {
        return out;
    }
    let mut run = 0usize;
    for i in 0..src.len() {
        run = if src[i].is_some() { run + 1 } else { 0 };
        if run >= len {
            out[i] = fin(f(i));
        }
    }
    out
}

pub fn sum(src: &[Option<f64>], len: usize) -> S {
    win(src, len, |i| {
        let mut s = 0.0;
        for j in i + 1 - len..=i {
            s += at(src, j);
        }
        s
    })
}

pub fn sma(src: &[Option<f64>], len: usize) -> S {
    map(&sum(src, len), |s| s / len as f64)
}

/// Recursive average seeded by the mean of its first `len` values; seeds again after a hole.
fn smooth(src: &[Option<f64>], len: usize, alpha: f64) -> S {
    let mut out = vec![None; src.len()];
    if len == 0 {
        return out;
    }
    let mut prev: Option<f64> = None;
    let mut run = 0usize;
    let mut acc = 0.0;
    for i in 0..src.len() {
        let Some(x) = src[i] else {
            prev = None;
            run = 0;
            acc = 0.0;
            continue;
        };
        match prev {
            None => {
                acc += x;
                run += 1;
                if run == len {
                    prev = Some(acc / len as f64);
                    out[i] = prev;
                }
            }
            Some(p) => {
                prev = Some(alpha * x + (1.0 - alpha) * p);
                out[i] = prev;
            }
        }
    }
    out
}

pub fn ema(src: &[Option<f64>], len: usize) -> S {
    smooth(src, len, 2.0 / (len as f64 + 1.0))
}

/// Wilder's average (RMA, SMMA).
pub fn rma(src: &[Option<f64>], len: usize) -> S {
    smooth(src, len, 1.0 / len as f64)
}

pub fn wma(src: &[Option<f64>], len: usize) -> S {
    let denom = (len * (len + 1)) as f64 / 2.0;
    win(src, len, |i| {
        let mut s = 0.0;
        for j in 0..len {
            s += at(src, i - j) * (len - j) as f64;
        }
        s / denom
    })
}

pub fn highest(src: &[Option<f64>], len: usize) -> S {
    win(src, len, |i| {
        let mut m = f64::NEG_INFINITY;
        for j in i + 1 - len..=i {
            if at(src, j) > m {
                m = at(src, j);
            }
        }
        m
    })
}

pub fn lowest(src: &[Option<f64>], len: usize) -> S {
    win(src, len, |i| {
        let mut m = f64::INFINITY;
        for j in i + 1 - len..=i {
            if at(src, j) < m {
                m = at(src, j);
            }
        }
        m
    })
}

/// Population standard deviation.
pub fn stdev(src: &[Option<f64>], len: usize) -> S {
    win(src, len, |i| {
        let mut mean = 0.0;
        for j in i + 1 - len..=i {
            mean += at(src, j);
        }
        mean /= len as f64;
        let mut s = 0.0;
        for j in i + 1 - len..=i {
            s += (at(src, j) - mean).powi(2);
        }
        (s / len as f64).sqrt()
    })
}

/// `src[i] - src[i - k]`.
pub fn change(src: &[Option<f64>], k: usize) -> S {
    (0..src.len())
        .map(|i| if i >= k { src[i].zip(src[i - k]).map(|(x, y)| x - y) } else { None })
        .collect()
}

/// Percent change over `k` bars.
pub fn roc(src: &[Option<f64>], k: usize) -> S {
    (0..src.len())
        .map(|i| {
            if i < k {
                return None;
            }
            match (src[i], src[i - k]) {
                (Some(x), Some(y)) if y != 0.0 => fin((x - y) / y * 100.0),
                _ => None,
            }
        })
        .collect()
}

/// The series moved `k` bars to the right. What leaves the range is lost.
pub fn shift(src: &[Option<f64>], k: usize) -> S {
    (0..src.len()).map(|i| if i >= k { src[i - k] } else { None }).collect()
}

pub fn true_range(h: &[f64], l: &[f64], c: &[f64]) -> Vec<f64> {
    (0..c.len())
        .map(|i| {
            if i == 0 {
                h[0] - l[0]
            } else {
                (h[i] - l[i]).max((h[i] - c[i - 1]).abs()).max((l[i] - c[i - 1]).abs())
            }
        })
        .collect()
}

pub fn atr(h: &[f64], l: &[f64], c: &[f64], len: usize) -> S {
    rma(&some(&true_range(h, l, c)), len)
}

/// Wilder's RSI: 100 on gains only, 0 on losses only.
pub fn rsi(src: &[Option<f64>], len: usize) -> S {
    let ch = change(src, 1);
    let up = rma(&map(&ch, |x| x.max(0.0)), len);
    let dn = rma(&map(&ch, |x| (-x).max(0.0)), len);
    zip(&up, &dn, |u, d| Some(if d == 0.0 { 100.0 } else if u == 0.0 { 0.0 } else { 100.0 - 100.0 / (1.0 + u / d) }))
}

/// Least-squares line over each window: its value at the window's last bar, and the root mean
/// square of the residuals around it.
pub fn linreg(src: &[Option<f64>], len: usize) -> (S, S) {
    let n = src.len();
    let mut mid = vec![None; n];
    let mut dev = vec![None; n];
    if len < 2 {
        return (mid, dev);
    }
    let lf = len as f64;
    let sx = lf * (lf - 1.0) / 2.0;
    let sxx = (lf - 1.0) * lf * (2.0 * lf - 1.0) / 6.0;
    let den = lf * sxx - sx * sx;
    let mut run = 0usize;
    for i in 0..n {
        run = if src[i].is_some() { run + 1 } else { 0 };
        if run < len {
            continue;
        }
        let mut sy = 0.0;
        let mut sxy = 0.0;
        for k in 0..len {
            let y = at(src, i + 1 - len + k);
            sy += y;
            sxy += k as f64 * y;
        }
        let slope = (lf * sxy - sx * sy) / den;
        let icpt = (sy - slope * sx) / lf;
        let mut r = 0.0;
        for k in 0..len {
            r += (at(src, i + 1 - len + k) - (icpt + slope * k as f64)).powi(2);
        }
        mid[i] = fin(icpt + slope * (lf - 1.0));
        dev[i] = fin((r / lf).sqrt());
    }
    (mid, dev)
}

/// `mid + k * dev`, bar by bar: one edge of a channel.
pub fn offset(mid: &[Option<f64>], dev: &[Option<f64>], k: f64) -> S {
    zip(mid, dev, |m, d| Some(m + k * d))
}

/// The series times `k`.
pub fn scale(src: &[Option<f64>], k: f64) -> S {
    map(src, |x| x * k)
}

fn hl2(h: &[f64], l: &[f64]) -> S {
    (0..h.len()).map(|i| fin((h[i] + l[i]) / 2.0)).collect()
}

fn vol(x: f64) -> f64 {
    if x.is_finite() {
        x
    } else {
        0.0
    }
}

/// The calendar period a bar belongs to, in UTC: 1 day, 2 week (Monday), 3 month.
fn period_key(ms: i64, anchor: u8) -> i64 {
    let day = ms.div_euclid(86_400_000);
    match anchor {
        2 => (day + 3).div_euclid(7),
        3 => match time::OffsetDateTime::from_unix_timestamp_nanos(i128::from(ms) * 1_000_000) {
            Ok(d) => i64::from(d.year()) * 12 + i64::from(u8::from(d.month())) - 1,
            Err(_) => day,
        },
        _ => day,
    }
}

// ── Trend and averages ───────────────────────────────────────────────────────────

fn mid_range(h: &[f64], l: &[f64], len: usize) -> S {
    zip(&highest(&some(h), len), &lowest(&some(l), len), |a, b| Some((a + b) / 2.0))
}

/// Ichimoku: (tenkan, kijun, span A, span B). The spans are read `disp - 1` bars ahead of the
/// bars they are computed on. The lagging line is left out: it is the close of a later bar.
pub fn ichimoku(h: &[f64], l: &[f64], conv: usize, base: usize, span_b: usize, disp: usize) -> (S, S, S, S) {
    let tenkan = mid_range(h, l, conv);
    let kijun = mid_range(h, l, base);
    let off = disp.saturating_sub(1);
    let a = shift(&zip(&tenkan, &kijun, |a, b| Some((a + b) / 2.0)), off);
    let b = shift(&mid_range(h, l, span_b), off);
    (tenkan, kijun, a, b)
}

/// VWAP that starts again with each day, week or month (UTC), with its volume-weighted
/// standard-deviation bands: (vwap, upper, lower). `None` while the period has no volume.
pub fn session_vwap(t: &[i64], h: &[f64], l: &[f64], c: &[f64], v: &[f64], anchor: u8, mult: f64) -> (S, S, S) {
    let n = c.len();
    let (mut vwap, mut upper, mut lower) = (vec![None; n], vec![None; n], vec![None; n]);
    if t.len() != n {
        return (vwap, upper, lower);
    }
    let mut key: Option<i64> = None;
    let (mut pv, mut vv, mut pv2) = (0.0, 0.0, 0.0);
    for i in 0..n {
        let k = period_key(t[i], anchor);
        if key != Some(k) {
            key = Some(k);
            pv = 0.0;
            vv = 0.0;
            pv2 = 0.0;
        }
        let tp = (h[i] + l[i] + c[i]) / 3.0;
        let w = vol(v[i]);
        pv += tp * w;
        vv += w;
        pv2 += tp * tp * w;
        if vv > 0.0 {
            let m = pv / vv;
            let sd = (pv2 / vv - m * m).max(0.0).sqrt();
            vwap[i] = fin(m);
            upper[i] = fin(m + mult * sd);
            lower[i] = fin(m - mult * sd);
        }
    }
    (vwap, upper, lower)
}

/// Kaufman's adaptive average: fast in a trend, slow in noise.
pub fn kama(src: &[Option<f64>], len: usize, fast: usize, slow: usize) -> S {
    let mut out = vec![None; src.len()];
    if len == 0 {
        return out;
    }
    let f = 2.0 / (fast as f64 + 1.0);
    let s = 2.0 / (slow as f64 + 1.0);
    let mut prev: Option<f64> = None;
    let mut run = 0usize;
    for i in 0..src.len() {
        let Some(x) = src[i] else {
            prev = None;
            run = 0;
            continue;
        };
        run += 1;
        if run <= len {
            continue;
        }
        let mut noise = 0.0;
        for j in i + 1 - len..=i {
            noise += (at(src, j) - at(src, j - 1)).abs();
        }
        let er = if noise != 0.0 { (x - at(src, i - len)).abs() / noise } else { 0.0 };
        let sc = (er * (f - s) + s).powi(2);
        let p = prev.unwrap_or_else(|| at(src, i - 1));
        let next = p + sc * (x - p);
        prev = Some(next);
        out[i] = fin(next);
    }
    out
}

/// Arnaud Legoux average: a Gaussian window pushed toward the latest bars.
pub fn alma(src: &[Option<f64>], len: usize, offset: f64, sigma: f64) -> S {
    if len == 0 {
        return vec![None; src.len()];
    }
    let m = offset * (len as f64 - 1.0);
    let s = len as f64 / sigma;
    let w: Vec<f64> = (0..len).map(|k| (-((k as f64 - m).powi(2)) / (2.0 * s * s)).exp()).collect();
    let norm: f64 = w.iter().sum();
    win(src, len, |i| {
        let mut acc = 0.0;
        for (k, wk) in w.iter().enumerate() {
            acc += at(src, i + 1 - len + k) * wk;
        }
        acc / norm
    })
}

/// Tillson T3: six chained EMAs recombined by the volume factor `a`.
pub fn t3(src: &[Option<f64>], len: usize, a: f64) -> S {
    let mut e = vec![ema(src, len)];
    for k in 1..6 {
        let next = ema(&e[k - 1], len);
        e.push(next);
    }
    let c1 = -a.powi(3);
    let c2 = 3.0 * a * a + 3.0 * a.powi(3);
    let c3 = -6.0 * a * a - 3.0 * a - 3.0 * a.powi(3);
    let c4 = 1.0 + 3.0 * a + a.powi(3) + 3.0 * a * a;
    (0..src.len())
        .map(|i| match e[5][i] {
            Some(e6) => fin(c1 * e6 + c2 * at(&e[4], i) + c3 * at(&e[3], i) + c4 * at(&e[2], i)),
            None => None,
        })
        .collect()
}

/// McGinley Dynamic: an average whose speed follows the price's own.
pub fn mcginley(src: &[Option<f64>], len: usize) -> S {
    let mut out = vec![None; src.len()];
    let seed = ema(src, len);
    let mut prev: Option<f64> = None;
    for i in 0..src.len() {
        let Some(x) = src[i] else {
            prev = None;
            continue;
        };
        let Some(p) = prev else {
            if let Some(s) = seed[i] {
                prev = Some(s);
                out[i] = Some(s);
            }
            continue;
        };
        let ratio = if p != 0.0 { x / p } else { 1.0 };
        let next = p + (x - p) / (len as f64 * ratio.powi(4));
        let kept = if next.is_finite() { next } else { p };
        prev = Some(kept);
        out[i] = Some(kept);
    }
    out
}

/// One line of the Bill Williams Alligator: a Wilder average of the median price, read
/// `ahead` bars after the bars it is computed on.
pub fn alligator(h: &[f64], l: &[f64], len: usize, ahead: usize) -> S {
    shift(&rma(&hl2(h, l), len), ahead)
}

/// Floor pivots from the previous day, week or month: `kind` 1 standard, 2 Fibonacci,
/// 3 Camarilla. Returns [P, R1, R2, R3, S1, S2, S3].
pub fn pivots(t: &[i64], h: &[f64], l: &[f64], c: &[f64], kind: u8, anchor: u8) -> Vec<S> {
    let n = c.len();
    let mut out: Vec<S> = (0..7).map(|_| vec![None; n]).collect();
    if t.len() != n {
        return out;
    }
    let mut key: Option<i64> = None;
    let (mut hi, mut lo, mut cl) = (f64::NEG_INFINITY, f64::INFINITY, 0.0);
    let mut lv: Option<[f64; 7]> = None;
    for i in 0..n {
        let k = period_key(t[i], anchor);
        if key != Some(k) {
            if key.is_some() {
                let p = (hi + lo + cl) / 3.0;
                let r = hi - lo;
                lv = Some(match kind {
                    2 => [p, p + 0.382 * r, p + 0.618 * r, p + r, p - 0.382 * r, p - 0.618 * r, p - r],
                    3 => {
                        let q = r * 1.1;
                        [p, cl + q / 12.0, cl + q / 6.0, cl + q / 4.0, cl - q / 12.0, cl - q / 6.0, cl - q / 4.0]
                    }
                    _ => [p, 2.0 * p - lo, p + r, hi + 2.0 * (p - lo), 2.0 * p - hi, p - r, lo - 2.0 * (hi - p)],
                });
            }
            key = Some(k);
            hi = f64::NEG_INFINITY;
            lo = f64::INFINITY;
        }
        if h[i] > hi {
            hi = h[i];
        }
        if l[i] < lo {
            lo = l[i];
        }
        cl = c[i];
        if let Some(lv) = lv {
            for j in 0..7 {
                out[j][i] = fin(lv[j]);
            }
        }
    }
    out
}

// ── Momentum ─────────────────────────────────────────────────────────────────────

/// Stochastic RSI: (%K, %D).
pub fn stoch_rsi(src: &[Option<f64>], rsi_len: usize, stoch_len: usize, k: usize, d: usize) -> (S, S) {
    let r = rsi(src, rsi_len);
    let hh = highest(&r, stoch_len);
    let ll = lowest(&r, stoch_len);
    let raw: S = (0..r.len())
        .map(|i| match (r[i], hh[i], ll[i]) {
            (Some(x), Some(hi), Some(lo)) => fin(if hi > lo { (x - lo) / (hi - lo) * 100.0 } else { 50.0 }),
            _ => None,
        })
        .collect();
    let kk = sma(&raw, k);
    let dd = sma(&kk, d);
    (kk, dd)
}

/// Wilder's directional movement: (+DI, -DI, ADX).
pub fn dmi(h: &[f64], l: &[f64], c: &[f64], len: usize, adx_len: usize) -> (S, S, S) {
    let n = c.len();
    let mut pdm = vec![None; n];
    let mut mdm = vec![None; n];
    for i in 1..n {
        let up = h[i] - h[i - 1];
        let down = l[i - 1] - l[i];
        pdm[i] = fin(if up > down && up > 0.0 { up } else { 0.0 });
        mdm[i] = fin(if down > up && down > 0.0 { down } else { 0.0 });
    }
    let tr = rma(&tr_from_second(h, l, c), len);
    let plus = zip(&rma(&pdm, len), &tr, |a, b| Some(if b != 0.0 { 100.0 * a / b } else { 0.0 }));
    let minus = zip(&rma(&mdm, len), &tr, |a, b| Some(if b != 0.0 { 100.0 * a / b } else { 0.0 }));
    let dx = zip(&plus, &minus, |a, b| Some(if a + b != 0.0 { 100.0 * (a - b).abs() / (a + b) } else { 0.0 }));
    let adx = rma(&dx, adx_len);
    (plus, minus, adx)
}

/// The true range from the second bar on (the first has no previous close).
fn tr_from_second(h: &[f64], l: &[f64], c: &[f64]) -> S {
    true_range(h, l, c).into_iter().enumerate().map(|(i, x)| if i == 0 { None } else { fin(x) }).collect()
}

/// Aroon: (up, down), how recently the highest high and the lowest low of the window were made.
pub fn aroon(h: &[f64], l: &[f64], len: usize) -> (S, S) {
    let n = h.len();
    let (mut up, mut down) = (vec![None; n], vec![None; n]);
    if len == 0 {
        return (up, down);
    }
    for i in len..n {
        let mut hi = i - len;
        let mut lo = i - len;
        for j in i - len + 1..=i {
            if h[j] >= h[hi] {
                hi = j;
            }
            if l[j] <= l[lo] {
                lo = j;
            }
        }
        up[i] = fin(100.0 * (len - (i - hi)) as f64 / len as f64);
        down[i] = fin(100.0 * (len - (i - lo)) as f64 / len as f64);
    }
    (up, down)
}

pub fn awesome(h: &[f64], l: &[f64], fast: usize, slow: usize) -> S {
    let m = hl2(h, l);
    zip(&sma(&m, fast), &sma(&m, slow), |a, b| Some(a - b))
}

/// Accelerator: the Awesome Oscillator less its own 5-bar average.
pub fn accelerator(h: &[f64], l: &[f64], fast: usize, slow: usize) -> S {
    let ao = awesome(h, l, fast, slow);
    zip(&ao, &sma(&ao, 5), |a, b| Some(a - b))
}

pub fn ultimate(h: &[f64], l: &[f64], c: &[f64], a: usize, b: usize, d: usize) -> S {
    let n = c.len();
    let mut bp = vec![None; n];
    let mut tr = vec![None; n];
    for i in 1..n {
        let lo = l[i].min(c[i - 1]);
        bp[i] = fin(c[i] - lo);
        tr[i] = fin(h[i].max(c[i - 1]) - lo);
    }
    let avg = |len: usize| zip(&sum(&bp, len), &sum(&tr, len), |x, y| Some(if y != 0.0 { x / y } else { 0.0 }));
    let (x, y, z) = (avg(a), avg(b), avg(d));
    (0..n)
        .map(|i| match (x[i], y[i], z[i]) {
            (Some(x), Some(y), Some(z)) => fin(100.0 * (4.0 * x + 2.0 * y + z) / 7.0),
            _ => None,
        })
        .collect()
}

/// True Strength Index and its signal.
pub fn tsi(src: &[Option<f64>], long: usize, short: usize, signal: usize) -> (S, S) {
    let pc = change(src, 1);
    let num = ema(&ema(&pc, long), short);
    let den = ema(&ema(&map(&pc, f64::abs), long), short);
    let line = zip(&num, &den, |a, b| Some(if b != 0.0 { 100.0 * a / b } else { 0.0 }));
    let sig = ema(&line, signal);
    (line, sig)
}

/// MACD as a percentage of the slow average: (line, signal, histogram).
pub fn ppo(src: &[Option<f64>], fast: usize, slow: usize, signal: usize) -> (S, S, S) {
    let line = zip(&ema(src, fast), &ema(src, slow), |f, s| if s != 0.0 { Some((f - s) / s * 100.0) } else { None });
    let sig = ema(&line, signal);
    let hist = zip(&line, &sig, |a, b| Some(a - b));
    (line, sig, hist)
}

/// Chande Momentum Oscillator.
pub fn cmo(src: &[Option<f64>], len: usize) -> S {
    let ch = change(src, 1);
    let up = sum(&map(&ch, |x| x.max(0.0)), len);
    let dn = sum(&map(&ch, |x| (-x).max(0.0)), len);
    zip(&up, &dn, |u, d| Some(if u + d != 0.0 { 100.0 * (u - d) / (u + d) } else { 0.0 }))
}

/// Ehlers' Fisher Transform of the median price, and the same line one bar late.
pub fn fisher(h: &[f64], l: &[f64], len: usize) -> (S, S) {
    let m = hl2(h, l);
    let hh = highest(&m, len);
    let ll = lowest(&m, len);
    let mut out = vec![None; m.len()];
    let (mut v, mut f) = (0.0f64, 0.0f64);
    for i in 0..m.len() {
        let (Some(hi), Some(lo)) = (hh[i], ll[i]) else { continue };
        let pos = if hi > lo { (at(&m, i) - lo) / (hi - lo) - 0.5 } else { 0.0 };
        v = (0.66 * pos + 0.67 * v).clamp(-0.999, 0.999);
        f = 0.5 * ((1.0 + v) / (1.0 - v)).ln() + 0.5 * f;
        out[i] = fin(f);
    }
    let trigger = shift(&out, 1);
    (out, trigger)
}

/// Vortex: (VI+, VI-).
pub fn vortex(h: &[f64], l: &[f64], c: &[f64], len: usize) -> (S, S) {
    let n = c.len();
    let mut vp = vec![None; n];
    let mut vm = vec![None; n];
    for i in 1..n {
        vp[i] = fin((h[i] - l[i - 1]).abs());
        vm[i] = fin((l[i] - h[i - 1]).abs());
    }
    let tr = sum(&tr_from_second(h, l, c), len);
    let plus = zip(&sum(&vp, len), &tr, |a, b| if b != 0.0 { Some(a / b) } else { None });
    let minus = zip(&sum(&vm, len), &tr, |a, b| if b != 0.0 { Some(a / b) } else { None });
    (plus, minus)
}

/// Coppock Curve: a weighted average of two rates of change.
pub fn coppock(src: &[Option<f64>], len: usize, long: usize, short: usize) -> S {
    wma(&zip(&roc(src, long), &roc(src, short), |a, b| Some(a + b)), len)
}

/// Pring's Know Sure Thing (10/15/20/30 rates of change) and its signal.
pub fn kst(src: &[Option<f64>], signal: usize) -> (S, S) {
    let part = |r: usize, s: usize| sma(&roc(src, r), s);
    let p = [part(10, 10), part(15, 10), part(20, 10), part(30, 15)];
    let line: S = (0..src.len())
        .map(|i| match (p[0][i], p[1][i], p[2][i], p[3][i]) {
            (Some(a), Some(b), Some(c), Some(d)) => fin(a + 2.0 * b + 3.0 * c + 4.0 * d),
            _ => None,
        })
        .collect();
    let sig = sma(&line, signal);
    (line, sig)
}

/// Detrended Price Oscillator: price against its average of half a cycle ago.
pub fn dpo(src: &[Option<f64>], len: usize) -> S {
    zip(src, &shift(&sma(src, len), len / 2 + 1), |a, b| Some(a - b))
}

/// Connors RSI: a short RSI, the RSI of the up/down streak and the rank of today's change.
pub fn connors_rsi(src: &[Option<f64>], rsi_len: usize, streak_len: usize, rank_len: usize) -> S {
    let n = src.len();
    let mut streak = vec![None; n];
    let mut s = 0.0f64;
    for i in 0..n {
        let prev = if i > 0 { src[i - 1] } else { None };
        s = match (src[i], prev) {
            (Some(x), Some(p)) if x > p => {
                if s > 0.0 {
                    s + 1.0
                } else {
                    1.0
                }
            }
            (Some(x), Some(p)) if x < p => {
                if s < 0.0 {
                    s - 1.0
                } else {
                    -1.0
                }
            }
            _ => 0.0,
        };
        streak[i] = src[i].map(|_| s);
    }
    let r1 = roc(src, 1);
    let rank = win(&r1, rank_len + 1, |i| {
        let mut below = 0usize;
        for j in i - rank_len..i {
            if at(&r1, j) <= at(&r1, i) {
                below += 1;
            }
        }
        100.0 * below as f64 / rank_len as f64
    });
    let a = rsi(src, rsi_len);
    let b = rsi(&streak, streak_len);
    (0..n)
        .map(|i| match (a[i], b[i], rank[i]) {
            (Some(a), Some(b), Some(r)) => fin((a + b + r) / 3.0),
            _ => None,
        })
        .collect()
}

/// Raschke's 3/10 oscillator: (the gap between two simple averages, its average).
pub fn raschke310(src: &[Option<f64>], fast: usize, slow: usize, signal: usize) -> (S, S) {
    let line = zip(&sma(src, fast), &sma(src, slow), |a, b| Some(a - b));
    let sig = sma(&line, signal);
    (line, sig)
}

/// WaveTrend: (WT1, WT2).
pub fn wave_trend(h: &[f64], l: &[f64], c: &[f64], channel: usize, average: usize) -> (S, S) {
    let ap: S = (0..c.len()).map(|i| fin((h[i] + l[i] + c[i]) / 3.0)).collect();
    let esa = ema(&ap, channel);
    let dev = ema(&zip(&ap, &esa, |a, b| Some((a - b).abs())), channel);
    let ci: S = (0..c.len())
        .map(|i| match (ap[i], esa[i], dev[i]) {
            (Some(x), Some(e), Some(d)) => fin(if d != 0.0 { (x - e) / (0.015 * d) } else { 0.0 }),
            _ => None,
        })
        .collect();
    let wt1 = ema(&ci, average);
    let wt2 = sma(&wt1, 4);
    (wt1, wt2)
}

/// QQE: (a smoothed RSI, the volatility stop that trails it).
pub fn qqe(src: &[Option<f64>], len: usize, smoothing: usize, factor: f64) -> (S, S) {
    let line = ema(&rsi(src, len), smoothing);
    let w = (len * 2).saturating_sub(1);
    let dar = map(&ema(&ema(&map(&change(&line, 1), f64::abs), w), w), |x| x * factor);
    let mut trail = vec![None; src.len()];
    let mut long: Option<f64> = None;
    let mut short: Option<f64> = None;
    let mut trend = 1;
    for i in 1..src.len() {
        let (Some(d), Some(px), Some(x)) = (dar[i], line[i - 1], line[i]) else { continue };
        let nl = x - d;
        let ns = x + d;
        let (pl, ps) = (long, short);
        long = Some(match pl {
            Some(pl) if px > pl && x > pl => pl.max(nl),
            _ => nl,
        });
        short = Some(match ps {
            Some(ps) if px < ps && x < ps => ps.min(ns),
            _ => ns,
        });
        if ps.is_some_and(|ps| x > ps) {
            trend = 1;
        } else if pl.is_some_and(|pl| x < pl) {
            trend = -1;
        }
        trail[i] = (if trend == 1 { long } else { short }).and_then(fin);
    }
    (line, trail)
}

/// DeMark-style sequential counts: (setup, countdown). Setup: consecutive closes above
/// (positive) or below (negative) the close four bars earlier, up to 9. Countdown: after a
/// finished setup, the bars closing beyond the high or low of two bars earlier, up to 13.
pub fn sequential(h: &[f64], l: &[f64], c: &[f64]) -> (S, S) {
    let n = c.len();
    let (mut setup, mut countdown) = (vec![None; n], vec![None; n]);
    let mut s = 0i32;
    let mut dir = 0i32;
    let mut cd = 0i32;
    for i in 4..n {
        let d = if c[i] > c[i - 4] {
            1
        } else if c[i] < c[i - 4] {
            -1
        } else {
            0
        };
        if d == 0 {
            s = 0;
        } else if s.signum() == d && s.abs() < 9 {
            s += d;
        } else {
            s = d;
        }
        setup[i] = Some(f64::from(s));
        if s.abs() == 9 {
            dir = d;
            cd = 0;
        }
        if dir != 0 && (if dir > 0 { c[i] >= h[i - 2] } else { c[i] <= l[i - 2] }) {
            cd += 1;
        }
        countdown[i] = Some(f64::from(dir * cd));
        if cd >= 13 {
            dir = 0;
            cd = 0;
        }
    }
    (setup, countdown)
}

// ── Volume ───────────────────────────────────────────────────────────────────────

/// Money-flow volume: the bar's volume signed by where it closed in its range.
fn flow_volume(h: &[f64], l: &[f64], c: &[f64], v: &[f64]) -> S {
    (0..c.len())
        .map(|i| fin(if h[i] > l[i] { (c[i] - l[i] - (h[i] - c[i])) / (h[i] - l[i]) * vol(v[i]) } else { 0.0 }))
        .collect()
}

fn volume(v: &[f64]) -> S {
    v.iter().map(|x| Some(vol(*x))).collect()
}

pub fn cmf(h: &[f64], l: &[f64], c: &[f64], v: &[f64], len: usize) -> S {
    zip(&sum(&flow_volume(h, l, c, v), len), &sum(&volume(v), len), |a, b| if b != 0.0 { Some(a / b) } else { None })
}

/// Accumulation/Distribution line.
pub fn adl(h: &[f64], l: &[f64], c: &[f64], v: &[f64]) -> S {
    let mut acc = 0.0;
    flow_volume(h, l, c, v)
        .into_iter()
        .map(|x| {
            acc += x.unwrap_or(f64::NAN);
            fin(acc)
        })
        .collect()
}

pub fn chaikin_osc(h: &[f64], l: &[f64], c: &[f64], v: &[f64], fast: usize, slow: usize) -> S {
    let line = adl(h, l, c, v);
    zip(&ema(&line, fast), &ema(&line, slow), |a, b| Some(a - b))
}

/// Elder's Force Index: the bar's price change times its volume, smoothed.
pub fn force_index(c: &[f64], v: &[f64], len: usize) -> S {
    ema(&zip(&change(&some(c), 1), &some(v), |d, x| Some(d * x)), len)
}

pub fn volume_ma(v: &[f64], len: usize) -> S {
    sma(&some(v), len)
}

pub fn relative_volume(v: &[f64], len: usize) -> S {
    let v = some(v);
    zip(&v, &sma(&v, len), |x, m| if m != 0.0 { Some(x / m) } else { None })
}

// ── Volatility and bands ─────────────────────────────────────────────────────────

/// Bollinger Bands: (mid, upper, lower).
pub fn bands(src: &[Option<f64>], len: usize, mult: f64) -> (S, S, S) {
    let mid = sma(src, len);
    let sd = stdev(src, len);
    let upper = zip(&mid, &sd, |m, s| Some(m + mult * s));
    let lower = zip(&mid, &sd, |m, s| Some(m - mult * s));
    (mid, upper, lower)
}

/// Where the price sits inside its Bollinger Bands: 0 on the lower, 1 on the upper.
pub fn percent_b(src: &[Option<f64>], len: usize, mult: f64) -> S {
    let (_, upper, lower) = bands(src, len, mult);
    (0..src.len())
        .map(|i| match (src[i], upper[i], lower[i]) {
            (Some(x), Some(u), Some(lo)) if u > lo => fin((x - lo) / (u - lo)),
            _ => None,
        })
        .collect()
}

/// Bollinger band width, in percent of the middle band.
pub fn band_width(src: &[Option<f64>], len: usize, mult: f64) -> S {
    let (mid, upper, lower) = bands(src, len, mult);
    (0..src.len())
        .map(|i| match (upper[i], lower[i], mid[i]) {
            (Some(u), Some(lo), Some(m)) if m != 0.0 => fin((u - lo) / m * 100.0),
            _ => None,
        })
        .collect()
}

/// Choppiness Index: 100 = sideways, 0 = a straight trend.
pub fn choppiness(h: &[f64], l: &[f64], c: &[f64], len: usize) -> S {
    let tr = sum(&some(&true_range(h, l, c)), len);
    let hh = highest(&some(h), len);
    let ll = lowest(&some(l), len);
    (0..c.len())
        .map(|i| match (tr[i], hh[i], ll[i]) {
            (Some(x), Some(hi), Some(lo)) if hi > lo && x > 0.0 => fin(100.0 * (x / (hi - lo)).log10() / (len as f64).log10()),
            _ => None,
        })
        .collect()
}

/// Annualized standard deviation of log returns, in percent.
pub fn historical_vol(src: &[Option<f64>], len: usize, per_year: f64) -> S {
    let r: S = (0..src.len())
        .map(|i| {
            if i == 0 {
                return None;
            }
            match (src[i], src[i - 1]) {
                (Some(x), Some(p)) if x > 0.0 && p > 0.0 => fin((x / p).ln()),
                _ => None,
            }
        })
        .collect();
    map(&stdev(&r, len), |s| 100.0 * s * per_year.sqrt())
}

/// Williams' Vix Fix: how far the low sits under the recent highest close, in percent.
pub fn vix_fix(c: &[f64], l: &[f64], len: usize) -> S {
    let hc = highest(&some(c), len);
    (0..c.len())
        .map(|i| match hc[i] {
            Some(x) if x != 0.0 => fin((x - l[i]) / x * 100.0),
            _ => None,
        })
        .collect()
}

/// Average daily range in percent: the mean of high/low over `len` bars.
pub fn adr_percent(h: &[f64], l: &[f64], len: usize) -> S {
    let ratio: S = (0..h.len()).map(|i| if l[i] != 0.0 { fin(h[i] / l[i]) } else { None }).collect();
    map(&sma(&ratio, len), |x| 100.0 * (x - 1.0))
}

// ── Squeeze, stops and trend followers ───────────────────────────────────────────

/// Squeeze Momentum: (momentum, on). `on` is 1 while the Bollinger Bands sit inside the
/// Keltner Channels, else 0.
pub fn squeeze(h: &[f64], l: &[f64], c: &[f64], len: usize, bb_mult: f64, kc_mult: f64) -> (S, S) {
    let cs = some(c);
    let (_, bb_up, bb_lo) = bands(&cs, len, bb_mult);
    let ma = sma(&cs, len);
    let range = sma(&some(&true_range(h, l, c)), len);
    let hh = highest(&some(h), len);
    let ll = lowest(&some(l), len);
    let on: S = (0..c.len())
        .map(|i| match (bb_up[i], bb_lo[i], range[i], ma[i]) {
            (Some(u), Some(lo), Some(r), Some(m)) => Some(if lo > m - kc_mult * r && u < m + kc_mult * r { 1.0 } else { 0.0 }),
            _ => None,
        })
        .collect();
    let delta: S = (0..c.len())
        .map(|i| match (hh[i], ll[i], ma[i]) {
            (Some(hi), Some(lo), Some(m)) => fin(c[i] - ((hi + lo) / 2.0 + m) / 2.0),
            _ => None,
        })
        .collect();
    (linreg(&delta, len).0, on)
}

/// UT Bot: an ATR trailing stop on the close.
pub fn ut_bot(h: &[f64], l: &[f64], c: &[f64], key: f64, len: usize) -> S {
    let n = c.len();
    let a = atr(h, l, c, len);
    let mut stop = vec![None; n];
    let mut prev: Option<f64> = None;
    for i in 1..n {
        let Some(av) = a[i] else { continue };
        let loss = key * av;
        let x = c[i];
        let px = c[i - 1];
        let s = match prev {
            None => x - loss,
            Some(p) if x > p && px > p => p.max(x - loss),
            Some(p) if x < p && px < p => p.min(x + loss),
            Some(p) => {
                if x > p {
                    x - loss
                } else {
                    x + loss
                }
            }
        };
        prev = Some(s);
        stop[i] = fin(s);
    }
    stop
}

/// Chandelier Exit: (long stop, short stop), each held while the close stays on its side.
pub fn chandelier(h: &[f64], l: &[f64], c: &[f64], len: usize, mult: f64) -> (S, S) {
    let n = c.len();
    let a = atr(h, l, c, len);
    let hh = highest(&some(h), len);
    let ll = lowest(&some(l), len);
    let (mut long, mut short) = (vec![None; n], vec![None; n]);
    let mut ls: Option<f64> = None;
    let mut ss: Option<f64> = None;
    for i in 1..n {
        let (Some(av), Some(hi), Some(lo)) = (a[i], hh[i], ll[i]) else { continue };
        let nl = hi - mult * av;
        let ns = lo + mult * av;
        ls = Some(match ls {
            Some(pl) if c[i - 1] > pl => nl.max(pl),
            _ => nl,
        });
        ss = Some(match ss {
            Some(ps) if c[i - 1] < ps => ns.min(ps),
            _ => ns,
        });
        long[i] = ls.and_then(fin);
        short[i] = ss.and_then(fin);
    }
    (long, short)
}

/// HalfTrend: a level that steps up with the lows in an uptrend and down with the highs in a
/// downtrend, flipping when the averages of the last `amp` bars cross the opposite extreme.
pub fn half_trend(h: &[f64], l: &[f64], c: &[f64], amp: usize) -> S {
    let n = c.len();
    let mut out = vec![None; n];
    let hh = highest(&some(h), amp);
    let ll = lowest(&some(l), amp);
    let hma = sma(&some(h), amp);
    let lma = sma(&some(l), amp);
    let mut trend = 0;
    let mut next = 0;
    let mut ext: Option<(f64, f64)> = None; // (max low, min high)
    let mut level: Option<f64> = None;
    for i in 1..n {
        let (Some(hm), Some(lm), Some(hi), Some(lo)) = (hma[i], lma[i], hh[i], ll[i]) else { continue };
        let (mut max_low, mut min_high) = ext.unwrap_or((l[i - 1], h[i - 1]));
        let was = trend;
        if next == 1 {
            max_low = lo.max(max_low);
            if hm < max_low && c[i] < l[i - 1] {
                trend = 1;
                next = 0;
                min_high = hi;
            }
        } else {
            min_high = hi.min(min_high);
            if lm > min_high && c[i] > h[i - 1] {
                trend = 0;
                next = 1;
                max_low = lo;
            }
        }
        ext = Some((max_low, min_high));
        let edge = if trend == 0 { max_low } else { min_high };
        level = Some(match level {
            None => edge,
            Some(lv) if was != trend => lv,
            Some(lv) => {
                if trend == 0 {
                    max_low.max(lv)
                } else {
                    min_high.min(lv)
                }
            }
        });
        out[i] = level.and_then(fin);
    }
    out
}

/// SSL Channel: (up, down), the averages of the highs and of the lows, swapped when the close
/// leaves them.
pub fn ssl(h: &[f64], l: &[f64], c: &[f64], len: usize) -> (S, S) {
    let mh = sma(&some(h), len);
    let ml = sma(&some(l), len);
    let (mut up, mut down) = (vec![None; c.len()], vec![None; c.len()]);
    let mut side = 0;
    for i in 0..c.len() {
        let (Some(a), Some(b)) = (mh[i], ml[i]) else { continue };
        if c[i] > a {
            side = 1;
        } else if c[i] < b {
            side = -1;
        }
        up[i] = Some(if side < 0 { b } else { a });
        down[i] = Some(if side < 0 { a } else { b });
    }
    (up, down)
}

/// Range Filter: (filter, upper, lower). The price, held still until it moves by more than its
/// smoothed average range.
pub fn range_filter(src: &[Option<f64>], len: usize, mult: f64) -> (S, S, S) {
    let n = src.len();
    let rng = map(&ema(&ema(&map(&change(src, 1), f64::abs), len), (len * 2).saturating_sub(1)), |x| x * mult);
    let (mut mid, mut upper, mut lower) = (vec![None; n], vec![None; n], vec![None; n]);
    let mut f: Option<f64> = None;
    for i in 0..n {
        let (Some(r), Some(x)) = (rng[i], src[i]) else { continue };
        let v = match f {
            None => x,
            Some(p) if x > p => p.max(x - r),
            Some(p) => p.min(x + r),
        };
        f = Some(v);
        mid[i] = fin(v);
        upper[i] = fin(v + r);
        lower[i] = fin(v - r);
    }
    (mid, upper, lower)
}

/// Waddah Attar Explosion, trend part: the change of a MACD scaled by `sens` (signed).
pub fn waddah_trend(c: &[f64], sens: f64, fast: usize, slow: usize) -> S {
    let cs = some(c);
    let line = zip(&ema(&cs, fast), &ema(&cs, slow), |a, b| Some(a - b));
    map(&change(&line, 1), |x| x * sens)
}

/// Waddah Attar Explosion, explosion part: the width of the Bollinger Bands.
pub fn waddah_explosion(c: &[f64], len: usize, mult: f64) -> S {
    map(&stdev(&some(c), len), |s| 2.0 * mult * s)
}

// ── Patterns and methods ─────────────────────────────────────────────────────────

/// Elder Ray: (bull power, bear power).
pub fn elder_ray(h: &[f64], l: &[f64], c: &[f64], len: usize) -> (S, S) {
    let e = ema(&some(c), len);
    (zip(&some(h), &e, |a, b| Some(a - b)), zip(&some(l), &e, |a, b| Some(a - b)))
}

/// Elder's Impulse System: +1 when the average and the MACD histogram both rise, -1 when both
/// fall, 0 otherwise.
pub fn impulse(c: &[f64], len: usize, fast: usize, slow: usize, signal: usize) -> S {
    let cs = some(c);
    let e = change(&ema(&cs, len), 1);
    let line = zip(&ema(&cs, fast), &ema(&cs, slow), |a, b| Some(a - b));
    let hist = change(&zip(&line, &ema(&line, signal), |a, b| Some(a - b)), 1);
    zip(&e, &hist, |a, b| {
        Some(if a > 0.0 && b > 0.0 {
            1.0
        } else if a < 0.0 && b < 0.0 {
            -1.0
        } else {
            0.0
        })
    })
}

/// Darvas box: (top, bottom). After a new `len`-bar high that the next bars fail to beat, the
/// box runs from that high down to the lowest low of the window, until the next one forms.
pub fn darvas(h: &[f64], l: &[f64], len: usize) -> (S, S) {
    let n = h.len();
    let (mut top, mut bottom) = (vec![None; n], vec![None; n]);
    if len < 3 {
        return (top, bottom);
    }
    let hs = some(h);
    let k1 = highest(&hs, len);
    let k2 = highest(&hs, len - 1);
    let k3 = highest(&hs, len - 2);
    let ll = lowest(&some(l), len);
    let mut new_high: Option<f64> = None;
    let mut since: Option<usize> = None;
    let (mut t, mut b) = (None, None);
    for i in 1..n {
        if k1[i - 1].is_some_and(|k| h[i] > k) {
            new_high = Some(h[i]);
            since = Some(0);
        } else if let Some(s) = since {
            since = Some(s + 1);
        }
        if since == Some(len - 2) {
            if let (Some(a), Some(bb)) = (k3[i], k2[i]) {
                if a < bb {
                    t = new_high;
                    b = ll[i];
                }
            }
        }
        top[i] = t;
        bottom[i] = b;
    }
    (top, bottom)
}

/// The highest high of the `len` bars before this one.
pub fn prior_high(h: &[f64], len: usize) -> S {
    shift(&highest(&some(h), len), 1)
}

/// The lowest low of the `len` bars before this one.
pub fn prior_low(l: &[f64], len: usize) -> S {
    shift(&lowest(&some(l), len), 1)
}

/// Minervini's Trend Template without the relative-strength rank, which needs a universe: how
/// many of its 7 price conditions hold on each bar. `year` = bars in 52 weeks.
pub fn trend_template(h: &[f64], l: &[f64], c: &[f64], year: usize) -> S {
    let cs = some(c);
    let s50 = sma(&cs, 50);
    let s150 = sma(&cs, 150);
    let s200 = sma(&cs, 200);
    let hi = highest(&some(h), year);
    let lo = lowest(&some(l), year);
    (0..c.len())
        .map(|i| {
            if i < 21 {
                return None;
            }
            let (Some(old200), Some(hi), Some(lo)) = (s200[i - 21], hi[i], lo[i]) else { return None };
            let (a50, a150, a200) = (at(&s50, i), at(&s150, i), at(&s200, i));
            let x = c[i];
            let rules = [
                x > a150 && x > a200,
                a150 > a200,
                a200 > old200,
                a50 > a150 && a50 > a200,
                x > a50,
                x >= lo * 1.3,
                x >= hi * 0.75,
            ];
            Some(rules.iter().filter(|r| **r).count() as f64)
        })
        .collect()
}

/// Mayer Multiple: the price over its long average.
pub fn mayer(c: &[f64], len: usize) -> S {
    let cs = some(c);
    zip(&cs, &sma(&cs, len), |x, m| if m != 0.0 { Some(x / m) } else { None })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(a: &[f64]) -> S {
        some(a)
    }

    #[test]
    fn averages_seed_on_a_full_window_and_again_after_a_hole() {
        assert_eq!(sma(&s(&[1.0, 2.0, 3.0, 4.0]), 2), vec![None, Some(1.5), Some(2.5), Some(3.5)]);
        assert_eq!(ema(&[Some(1.0), Some(3.0), None, Some(5.0), Some(7.0)], 2), vec![None, Some(2.0), None, None, Some(6.0)]);
        assert_eq!(rma(&s(&[2.0, 4.0, 6.0]), 2)[2], Some(4.5));
        assert_eq!(shift(&s(&[1.0, 2.0, 3.0]), 1), vec![None, Some(1.0), Some(2.0)]);
    }

    #[test]
    fn rsi_is_100_on_a_rise_and_0_on_a_fall() {
        assert_eq!(rsi(&s(&[1.0, 2.0, 3.0, 4.0, 5.0, 6.0]), 3).last().copied().flatten(), Some(100.0));
        assert_eq!(rsi(&s(&[6.0, 5.0, 4.0, 3.0, 2.0, 1.0]), 3).last().copied().flatten(), Some(0.0));
    }

    #[test]
    fn session_vwap_starts_again_each_utc_day() {
        let h = 3_600_000i64;
        let t0 = 1_767_571_200_000i64; // 2026-01-05T00:00Z
        let t = [t0, t0 + h, t0 + 23 * h, t0 + 24 * h];
        let p = [10.0, 20.0, 30.0, 50.0];
        let (vwap, upper, _) = session_vwap(&t, &p, &p, &p, &[1.0, 1.0, 2.0, 5.0], 1, 2.0);
        assert_eq!(vwap, vec![Some(10.0), Some(15.0), Some(22.5), Some(50.0)]);
        assert_eq!(upper[1], Some(25.0));
        // Bars without a clock: no value rather than a guess.
        assert!(session_vwap(&[], &p, &p, &p, &[1.0; 4], 1, 2.0).0.iter().all(Option::is_none));
    }

    #[test]
    fn pivots_come_from_the_previous_period() {
        let d = 86_400_000i64;
        let t0 = 1_767_571_200_000i64;
        let lv = pivots(&[t0, t0 + d, t0 + 2 * d], &[12.0, 20.0, 30.0], &[8.0, 15.0, 25.0], &[10.0, 18.0, 28.0], 1, 1);
        assert_eq!(lv[0][0], None);
        assert_eq!(lv[0][1], Some(10.0));
        assert_eq!(lv[1][1], Some(12.0));
        assert_eq!(lv[4][1], Some(8.0));
        assert_eq!(lv[3][1], Some(16.0));
    }

    #[test]
    fn month_keys_follow_the_calendar() {
        let jan31 = 1_769_817_600_000i64; // 2026-01-31T00:00Z
        assert_eq!(period_key(jan31, 3) + 1, period_key(jan31 + 86_400_000, 3));
        // Sunday and Monday fall in different weeks.
        let sun = 1_767_484_800_000i64; // 2026-01-04
        assert_eq!(period_key(sun, 2) + 1, period_key(sun + 86_400_000, 2));
    }

    #[test]
    fn sequential_counts_to_nine_then_starts_over() {
        let c: Vec<f64> = (0..30).map(|i| 100.0 + f64::from(i)).collect();
        let h: Vec<f64> = c.iter().map(|x| x + 0.5).collect();
        let l: Vec<f64> = c.iter().map(|x| x - 0.5).collect();
        let (setup, countdown) = sequential(&h, &l, &c);
        assert_eq!(setup[12], Some(9.0));
        assert_eq!(setup[13], Some(1.0));
        assert_eq!(countdown[12], Some(1.0));
    }

    /// No study reads a later bar: its value at bar `i` is the same whether the series stops
    /// there or runs on.
    #[test]
    fn no_study_reads_the_future() {
        use crate::backtest::{resolve_builtin, specs, Bars};
        let n = 700usize;
        let mut x = 7u64;
        let mut next = || {
            x = (x * 1103515245 + 12345) % 2147483648;
            x as f64 / 2147483648.0
        };
        let (mut o, mut h, mut l, mut c, mut v) = (vec![], vec![], vec![], vec![], vec![]);
        let mut close = 100.0f64;
        for _ in 0..n {
            let open = close;
            close *= 1.0 + (next() - 0.48) * 0.03;
            o.push(open);
            h.push(close.max(open) * (1.0 + next() * 0.01));
            l.push(close.min(open) * (1.0 - next() * 0.01));
            c.push(close);
            v.push(1000.0 + (next() * 5000.0).floor());
        }
        let ts: Vec<String> = (0..n as i64)
            .map(|i| {
                time::OffsetDateTime::from_unix_timestamp(1_767_571_200 + i * 3600)
                    .unwrap()
                    .format(&time::format_description::well_known::Rfc3339)
                    .unwrap()
            })
            .collect();
        let bars = |k: usize| Bars { ticker: "", ts: &ts[..k], open: &o[..k], high: &h[..k], low: &l[..k], close: &c[..k], volume: &v[..k], quotes: None, sub: None, script: None };
        for spec in specs::INDICATOR_SPECS {
            let full = resolve_builtin(spec.name, 0, 0, 0, 0.0, 0, &bars(n));
            for cut in [n - 1, n - 37, n / 2] {
                let part = resolve_builtin(spec.name, 0, 0, 0, 0.0, 0, &bars(cut));
                assert_eq!(part[..], full[..cut], "{} reads past bar {}", spec.name, cut - 1);
            }
        }
    }
}
