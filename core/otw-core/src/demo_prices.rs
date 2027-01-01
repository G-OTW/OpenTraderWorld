//! Real daily prices for the demo seed: what the journal, the portfolio, the watchlist, the
//! net-worth sheet and the webhook samples are priced from, so they agree with the charts.
//!
//! Downloaded once per seed from the same keyless providers as the demo datasets, kept in
//! memory. Best-effort per symbol: a symbol with no bars leaves the fixture's own figure.

use std::collections::HashMap;

use otw_store::histdata::Bar;
use time::{Date, Duration, OffsetDateTime};

/// How far back a fixture may ask for a price (the net-worth sheet goes back a year).
const DAYS: i64 = 400;
/// How many days a seeded trade may move to find a market that did what its story says.
const SHIFT: i32 = 5;

/// (name in the fixtures, provider, asset type, the provider's own symbol)
const SYMBOLS: &[(&str, &str, &str, &str)] = &[
    ("BTC-USD", "binance", "crypto", "BTCUSDT"),
    ("ETH-USD", "binance", "crypto", "ETHUSDT"),
    ("SOL-USD", "binance", "crypto", "SOLUSDT"),
    ("AAPL", "yahoo", "equity", "AAPL"),
    ("NVDA", "yahoo", "equity", "NVDA"),
    ("TSLA", "yahoo", "equity", "TSLA"),
    ("MSFT", "yahoo", "equity", "MSFT"),
    ("AMZN", "yahoo", "equity", "AMZN"),
    ("META", "yahoo", "equity", "META"),
    ("GOOGL", "yahoo", "equity", "GOOGL"),
    ("AMD", "yahoo", "equity", "AMD"),
    ("NFLX", "yahoo", "equity", "NFLX"),
    ("SPY", "yahoo", "equity", "SPY"),
    ("QQQ", "yahoo", "equity", "QQQ"),
    ("AIR.PA", "yahoo", "equity", "AIR.PA"),
    ("MC.PA", "yahoo", "equity", "MC.PA"),
    ("ASML.AS", "yahoo", "equity", "ASML.AS"),
    ("SAP.DE", "yahoo", "equity", "SAP.DE"),
    ("VWCE.DE", "yahoo", "equity", "VWCE.DE"),
    ("EURUSD", "yahoo", "fx", "EURUSD=X"),
    ("GBPUSD", "yahoo", "fx", "GBPUSD=X"),
    ("XAUUSD", "yahoo", "future", "GC=F"),
];

#[derive(Debug, Clone, Copy)]
struct Day {
    date: Date,
    low: f64,
    high: f64,
    close: f64,
}

pub(crate) struct Prices {
    today: Date,
    days: HashMap<String, Vec<Day>>,
}

/// A trade as a fixture tells it: when, which way, how it ended.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Story {
    pub days_ago: i32,
    pub held: i32,
    pub entry: f64,
    pub exit: f64,
    pub qty: f64,
    pub stop: f64,
}

/// An open position re-priced on the market.
#[derive(Debug, Clone, Copy)]
pub(crate) struct Open {
    pub entry: f64,
    pub qty: f64,
    pub stop: f64,
}

/// A price as a venue quotes it: cents, or four decimals under ten (currencies).
pub(crate) fn tick(v: f64) -> f64 {
    let p = if v.abs() < 10.0 { 1e4 } else { 100.0 };
    (v * p).round() / p
}

/// A quantity near `want`, in the steps the fixture's own quantity used: whole shares, lots
/// of a thousand, or a fraction of a coin.
fn lot(want: f64, original: f64) -> f64 {
    let step = if original >= 1000.0 {
        1000.0
    } else if original.fract() == 0.0 {
        1.0
    } else {
        0.001
    };
    let n = (want / step).round().max(1.0);
    // Through the inverse when it is a fraction, so 0.123 stays 0.123.
    if step < 1.0 { n / (1.0 / step).round() } else { n * step }
}

impl Prices {
    pub(crate) async fn load() -> Self {
        let today = OffsetDateTime::now_utc().date();
        let mut days = HashMap::new();
        for (name, provider, asset, symbol) in SYMBOLS {
            match fetch(provider, asset, symbol).await {
                Ok(bars) if !bars.is_empty() => {
                    days.insert(name.to_string(), of_bars(&bars));
                }
                Ok(_) => eprintln!("price {name}: no bars, the fixture's own figure is kept"),
                Err(e) => eprintln!("price {name}: skipped ({e:#}), the fixture's own figure is kept"),
            }
            tokio::time::sleep(std::time::Duration::from_millis(250)).await;
        }
        println!("prices: {} of {} symbols", days.len(), SYMBOLS.len());
        Self { today, days }
    }

    fn series(&self, name: &str) -> Option<&[Day]> {
        // The swing book trades the same coin under its own ticker.
        let name = name.strip_suffix("-SWING").unwrap_or(name);
        self.days.get(name).map(Vec::as_slice)
    }

    fn ago(&self, d: Date) -> i32 {
        (self.today - d).whole_days() as i32
    }

    /// Position of the last day at or before `days_ago`.
    fn index(&self, s: &[Day], days_ago: i32) -> Option<usize> {
        let on = self.today - Duration::days(days_ago as i64);
        s.iter().rposition(|d| d.date <= on)
    }

    /// The close of the last session at or before `days_ago`.
    pub(crate) fn at(&self, name: &str, days_ago: i32) -> Option<f64> {
        let s = self.series(name)?;
        Some(s[self.index(s, days_ago)?].close)
    }

    pub(crate) fn last(&self, name: &str) -> Option<f64> {
        self.at(name, 0)
    }

    /// The lowest low and the highest high since `days_ago`.
    pub(crate) fn range(&self, name: &str, days_ago: i32) -> Option<(f64, f64)> {
        let s = self.series(name)?;
        let from = &s[self.index(s, days_ago)?..];
        Some((from.iter().map(|d| d.low).fold(f64::INFINITY, f64::min), from.iter().map(|d| d.high).fold(f64::NEG_INFINITY, f64::max)))
    }

    /// Daily closes as `(epoch seconds of the day, close)`, oldest first.
    pub(crate) fn closes(&self, name: &str) -> Option<Vec<(i64, f64)>> {
        Some(self.series(name)?.iter().map(|d| (d.date.midnight().assume_utc().unix_timestamp(), d.close)).collect())
    }

    /// A closed trade put on the real market: the days near the story's where the price moved
    /// the way it says, at their closes. The result in money and in multiples of the stop
    /// stays the story's, as far as the position keeps a comparable size. Unchanged when the
    /// market did nothing like it, or is not known.
    pub(crate) fn closed(&self, name: &str, t: Story) -> Story {
        self.near(name, t, SHIFT)
    }

    /// [`Self::closed`] on the story's own days, for trades told as a sequence.
    pub(crate) fn closed_on_its_day(&self, name: &str, t: Story) -> Story {
        self.near(name, t, 0)
    }

    fn near(&self, name: &str, t: Story, shift: i32) -> Story {
        let Some(s) = self.series(name) else { return t };
        let want = t.exit / t.entry - 1.0;
        let mut best: Option<(f64, usize, usize)> = None;
        for shift in -shift..=shift {
            let entry_ago = t.days_ago + shift;
            let exit_ago = entry_ago - t.held;
            if exit_ago < 1 {
                continue;
            }
            let (Some(i), Some(j)) = (self.index(s, entry_ago), self.index(s, exit_ago)) else { continue };
            if j <= i {
                continue;
            }
            let got = s[j].close / s[i].close - 1.0;
            if got * want <= 0.0 {
                continue;
            }
            // Nearest in size first, nearest in time between equals.
            let cost = (got.abs() / want.abs()).ln().abs() + 0.05 * shift.abs() as f64;
            if best.is_none_or(|(c, _, _)| cost < c) {
                best = Some((cost, i, j));
            }
        }
        let Some((_, i, j)) = best else {
            // The market never went that way: keep the move, from a real entry.
            let Some(i) = self.index(s, t.days_ago) else { return t };
            let k = s[i].close / t.entry;
            return Story { days_ago: self.ago(s[i].date), entry: tick(s[i].close), exit: tick(t.exit * k), stop: tick(t.stop * k), qty: lot(t.qty / k, t.qty), ..t };
        };
        let (entry, exit) = (s[i].close, s[j].close);
        let got = exit / entry - 1.0;
        let notional = t.qty * t.entry;
        let same_result = t.qty * (t.exit - t.entry) / (exit - entry);
        let qty = same_result.clamp(0.5 * notional / entry, 2.0 * notional / entry);
        let risk = (t.stop / t.entry - 1.0) * (got / want);
        let (entry_ago, exit_ago) = (self.ago(s[i].date), self.ago(s[j].date));
        Story {
            days_ago: entry_ago,
            held: entry_ago - exit_ago,
            entry: tick(entry),
            exit: tick(exit),
            qty: lot(qty, t.qty),
            stop: tick(entry * (1.0 + risk)),
        }
    }

    /// An open position entered at the real close of its day, of the same size in money. Its
    /// stop stays at the planned distance, or beyond the worst price since: a position whose
    /// stop was already hit would not be open.
    pub(crate) fn open(&self, name: &str, long: bool, days_ago: i32, t: Open) -> Open {
        let (Some(entry), Some((low, high))) = (self.at(name, days_ago), self.range(name, days_ago)) else { return t };
        let planned = entry * t.stop / t.entry;
        let stop = if long { planned.min(low * 0.985) } else { planned.max(high * 1.015) };
        Open { entry: tick(entry), qty: lot(t.qty * t.entry / entry, t.qty), stop: tick(stop) }
    }
}

fn of_bars(bars: &[Bar]) -> Vec<Day> {
    let mut out: Vec<Day> = bars.iter().map(|b| Day { date: b.ts.date(), low: b.low, high: b.high, close: b.close }).collect();
    out.sort_by_key(|d| d.date);
    out.dedup_by_key(|d| d.date);
    out
}

async fn fetch(provider: &str, asset: &str, symbol: &str) -> anyhow::Result<Vec<Bar>> {
    let client = reqwest::Client::builder()
        .user_agent("Mozilla/5.0 (compatible; OpenTraderWorld demo seed)")
        .timeout(std::time::Duration::from_secs(60))
        .build()?;
    let to = OffsetDateTime::now_utc();
    // One request holds it: both venues serve a thousand daily bars at a time.
    let chunk = crate::histdata::connector_for(provider)?
        .fetch_chunk(&client, &HashMap::new(), symbol, asset, "1d", to - Duration::days(DAYS), to)
        .await?;
    Ok(chunk.bars)
}

#[cfg(test)]
impl Prices {
    /// Prices over the given closes, the last one yesterday, one a day.
    pub(crate) fn fixed(series: &[(&str, &[f64])]) -> Self {
        let today = time::macros::date!(2027 - 01 - 02);
        let days = series
            .iter()
            .map(|(name, closes)| {
                let n = closes.len() as i64;
                let days = closes.iter().enumerate().map(|(i, c)| Day { date: today - Duration::days(n - i as i64), low: c * 0.99, high: c * 1.01, close: *c });
                (name.to_string(), days.collect())
            })
            .collect();
        Self { today, days }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LONG: Story = Story { days_ago: 10, held: 2, entry: 100.0, exit: 105.0, qty: 10.0, stop: 97.5 };

    #[test]
    fn a_closed_trade_takes_the_near_days_that_moved_its_way() {
        // Falls all along, but for one rise between 12 and 10 days ago.
        let mut closes: Vec<f64> = (0..30).map(|i| 400.0 - 2.0 * i as f64).collect();
        let at = |ago: usize| 30 - ago;
        closes[at(12)] = 300.0;
        closes[at(11)] = 306.0;
        closes[at(10)] = 312.0;
        let p = Prices::fixed(&[("AAPL", &closes)]);
        let t = p.closed("AAPL", LONG);
        assert_eq!((t.days_ago, t.held, t.entry, t.exit), (12, 2, 300.0, 312.0));
        // Same money made and same multiple of the risk as the story: +50, twice the stop.
        assert!((t.qty * (t.exit - t.entry) - 50.0).abs() <= 12.0, "{t:?}");
        assert!(((t.exit - t.entry) / (t.entry - t.stop) - 2.0).abs() < 0.01, "{t:?}");
    }

    #[test]
    fn a_story_the_market_never_told_keeps_its_move_from_a_real_entry() {
        let closes: Vec<f64> = (0..30).map(|i| 400.0 - 2.0 * i as f64).collect();
        let t = Prices::fixed(&[("AAPL", &closes)]).closed("AAPL", LONG);
        assert_eq!((t.days_ago, t.held, t.entry), (10, 2, 360.0));
        assert_eq!((t.exit, t.stop), (378.0, 351.0));
        // No price at all: the fixture as written.
        let t = Prices::fixed(&[]).closed("AAPL", LONG);
        assert_eq!((t.entry, t.exit, t.qty), (100.0, 105.0, 10.0));
    }

    #[test]
    fn an_open_position_has_a_stop_the_market_did_not_hit() {
        let p = Prices::fixed(&[("BTC-USD", &[50_000.0, 44_000.0, 48_000.0])]);
        let o = p.open("BTC-USD", true, 3, Open { entry: 100_000.0, qty: 0.12, stop: 97_000.0 });
        assert_eq!((o.entry, o.qty), (50_000.0, 0.24));
        assert!(o.stop < 44_000.0 * 0.99, "{o:?}");
        let o = p.open("BTC-USD", false, 2, Open { entry: 100_000.0, qty: 0.12, stop: 120_000.0 });
        assert_eq!(o.stop, 52_800.0);
        assert!(p.at("BTC-USD-SWING", 1) == Some(48_000.0) && p.at("BTC-USD", 9).is_none());
    }

    #[test]
    fn quantities_keep_the_step_of_the_fixture() {
        assert_eq!(lot(12.4, 10.0), 12.0);
        assert_eq!(lot(0.2, 10.0), 1.0);
        assert_eq!(lot(0.12345, 0.15), 0.123);
        assert_eq!(lot(38_400.0, 40_000.0), 38_000.0);
    }
}
