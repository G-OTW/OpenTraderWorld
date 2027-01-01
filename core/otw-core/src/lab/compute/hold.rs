//! `condition_hold`: the backtest rule "enter when a condition fires, hold N bars, optional
//! stop and target, long or short", computed in the Lab over the stored bars. The Backtest
//! engine cannot express it: it has no exit after a number of bars held, and no operand for a
//! gap against the previous close. The condition is the event study's own
//! (`quant::events::fire`); the bars are the ones the Backtest engine trades by default, split
//! and dividend adjusted where the dataset stores an adjusted series (`super::load_adjusted`),
//! so the rule and a saved strategy over one dataset share their prices and their buy and hold.
//!
//! Execution, the way a broker would fill it:
//! - the condition is judged at a bar's close; the entry is at the next bar's open;
//! - one position at a time: a condition that fires while in a position is not traded, the
//!   close of the last held bar included (the position is still open then; it exits at the
//!   next open);
//! - the time exit is at the open of the bar after `hold` bars held (entry bar included);
//! - a stop or a target is checked on every bar held, the entry bar included: a bar that opens
//!   past the level fills at its open, one that trades through it fills at the level; when one
//!   bar touches both, the stop is taken (the order inside a bar is unknown, the worse case is
//!   assumed);
//! - a position still open on the last bar closes at its close (`closed_at_end`);
//! - costs are the Backtest module's defaults (`backtest::Fees`, `backtest::Slippage` and the
//!   settings' `spread_pct`), applied on each fill: half the spread and the slippage worsen
//!   the price, the fee is a percent of the notional.
//!
//! The whole equity is in each trade, compounded; equity is marked to the close on every bar.

use serde_json::{json, Value};

use crate::quant::events::{self as ev, Condition};

/// The rule, as the catalog's `condition_hold` form builds it (percents already fractions).
#[derive(Debug, Clone)]
pub struct Rule {
    pub long: bool,
    pub condition: Condition,
    pub hold: usize,
    pub stop: Option<f64>,
    pub target: Option<f64>,
}

impl Rule {
    /// Read the `rule` object of a backtest body.
    pub fn parse(v: &Value) -> Result<Rule, String> {
        let long = match v["direction"].as_str().unwrap_or("long") {
            "long" => true,
            "short" => false,
            other => return Err(format!("strategy.direction must be long or short, not {other}")),
        };
        let condition: Condition =
            serde_json::from_value(v["condition"].clone()).map_err(|e| format!("strategy.condition: {e}"))?;
        let hold = v["hold"].as_u64().ok_or("strategy.hold is required: the bars a position is held")? as usize;
        if !(1..=500).contains(&hold) {
            return Err(format!("strategy.hold must be from 1 to 500 bars, not {hold}"));
        }
        let pct = |k: &str| -> Result<Option<f64>, String> {
            match v[k].as_f64() {
                None => Ok(None),
                Some(x) if x > 0.0 && x < 10.0 => Ok(Some(x)),
                Some(x) => Err(format!("strategy.{k}_pct must be above 0, got {}", x * 100.0)),
            }
        };
        Ok(Rule { long, condition, hold, stop: pct("stop")?, target: pct("target")? })
    }
}

/// What a fill costs, from the Backtest module's defaults.
#[derive(Debug, Clone, Copy)]
pub struct Costs {
    /// Percent of the notional charged on each fill (the engine's `fees.amount`, kind `pct`).
    pub fee_pct: f64,
    /// Full spread as a fraction of the price; half of it on each fill.
    pub spread: f64,
    /// Slippage as a fraction of the price on each fill (the engine's `slippage.value`, kind
    /// `pct`).
    pub slippage: f64,
}

impl Costs {
    /// The Backtest module's defaults: what a run gets when its settings name no cost.
    pub fn backtest_defaults() -> Costs {
        let fees = crate::backtest::Fees::default();
        let slip = crate::backtest::Slippage::default();
        Costs {
            fee_pct: if fees.amount_kind == "pct" { fees.amount } else { 0.0 },
            spread: 0.0,
            slippage: if slip.kind == "pct" || slip.kind.is_empty() { slip.value } else { 0.0 },
        }
    }

    pub fn json(&self) -> Value {
        json!({
            "fee_pct": self.fee_pct, "spread_pct": self.spread * 100.0, "slippage_pct": self.slippage * 100.0,
            "source": "the Backtest module's defaults",
        })
    }

    /// The price a fill gets: worse by half the spread and the slippage.
    fn fill(&self, price: f64, buy: bool) -> f64 {
        let worse = self.spread / 2.0 + self.slippage;
        if buy { price * (1.0 + worse) } else { price * (1.0 - worse) }
    }
}

/// One closed trade, by bar index.
#[derive(Debug, Clone, PartialEq)]
pub struct Trade {
    pub signal_bar: usize,
    pub entry_bar: usize,
    pub exit_bar: usize,
    pub entry: f64,
    pub exit: f64,
    /// Net of costs, as a fraction of the equity put in.
    pub ret: f64,
    /// `time`, `stop`, `target` or `end`.
    pub reason: &'static str,
}

/// A simulation: its trades and the equity marked to each close (starting at 1).
#[derive(Debug, Clone)]
pub struct Sim {
    pub trades: Vec<Trade>,
    pub equity: Vec<f64>,
    pub signals: usize,
}

pub struct Bars<'a> {
    pub open: &'a [f64],
    pub high: &'a [f64],
    pub low: &'a [f64],
    pub close: &'a [f64],
    pub volume: &'a [f64],
    /// Per bar, whether a position may open on it (the study's clock rules, as the Backtest
    /// filters read them: entries only, an open position keeps its exits). `None` = always.
    pub may_open: Option<&'a [bool]>,
}

/// Run the rule over the bars.
pub fn simulate(rule: &Rule, b: &Bars<'_>, costs: &Costs) -> Sim {
    let n = b.close.len();
    let fired = ev::fire(&rule.condition, &ev::Series { open: b.open, close: b.close, volume: b.volume });
    let mut trades = Vec::new();
    let mut equity = vec![1.0; n];
    let mut cash = 1.0f64;
    let mut next_free = 0usize;
    let fee = costs.fee_pct / 100.0;
    for &s in &fired {
        let e = s + 1;
        if e >= n || e < next_free || b.may_open.is_some_and(|m| !m[e]) {
            continue;
        }
        let entry_raw = b.open[e];
        if entry_raw <= 0.0 {
            continue;
        }
        let entry = costs.fill(entry_raw, rule.long);
        let stop = rule.stop.map(|x| if rule.long { entry * (1.0 - x) } else { entry * (1.0 + x) });
        let target = rule.target.map(|x| if rule.long { entry * (1.0 + x) } else { entry * (1.0 - x) });
        let mut exit: Option<(usize, f64, &'static str)> = None;
        let last_held = (e + rule.hold - 1).min(n - 1);
        for j in e..=last_held {
            let (o, h, l) = (b.open[j], b.high[j], b.low[j]);
            // Past the level at the open (a gap): filled at the open. Within the bar: at the
            // level. The stop first when one bar reaches both.
            let stop_hit = stop.and_then(|s| {
                let gapped = j > e && if rule.long { o <= s } else { o >= s };
                let touched = if rule.long { l <= s } else { h >= s };
                gapped.then_some(o).or(touched.then_some(s))
            });
            let target_hit = target.and_then(|t| {
                let gapped = j > e && if rule.long { o >= t } else { o <= t };
                let touched = if rule.long { h >= t } else { l <= t };
                gapped.then_some(o).or(touched.then_some(t))
            });
            if let Some(px) = stop_hit {
                exit = Some((j, px, "stop"));
                break;
            }
            if let Some(px) = target_hit {
                exit = Some((j, px, "target"));
                break;
            }
        }
        // `next`: the first entry bar allowed after this trade. A signal is judged at its bar's
        // close: one whose bar closes while the position is open is not traded. A time exit
        // fills at the open of bar `e + hold`, so the last held bar (`e + hold - 1`) still
        // closes in the position and the first signal bar allowed is `e + hold` (entry the bar
        // after). A stop or a target fills inside bar `j`, so bar `j` closes flat.
        let (exit_bar, exit_raw, reason, next) = match exit {
            Some((j, px, why)) => (j, px, why, j + 1),
            None if e + rule.hold < n => (e + rule.hold, b.open[e + rule.hold], "time", e + rule.hold + 1),
            None => (n - 1, b.close[n - 1], "end", n),
        };
        let exit_px = costs.fill(exit_raw, !rule.long);
        let gross = if rule.long { exit_px / entry - 1.0 } else { 1.0 - exit_px / entry };
        let ret = gross - fee - fee * (exit_px / entry);
        // Marked to each close while held, from the equity before the trade.
        let start = cash;
        let marked_to = if reason == "time" { exit_bar - 1 } else { exit_bar };
        for (j, eq) in equity.iter_mut().enumerate().take(marked_to + 1).skip(e) {
            let px = if j == exit_bar && reason != "time" { exit_px } else { b.close[j] };
            let m = if rule.long { px / entry - 1.0 } else { 1.0 - px / entry };
            *eq = start * (1.0 + m - fee);
        }
        cash = start * (1.0 + ret);
        for eq in equity.iter_mut().skip(marked_to + 1) {
            *eq = cash;
        }
        if reason != "time" && exit_bar < n {
            equity[exit_bar] = cash;
        }
        trades.push(Trade { signal_bar: s, entry_bar: e, exit_bar, entry, exit: exit_px, ret, reason });
        next_free = next;
    }
    // Bars before the first trade, and after the last one, hold the cash.
    Sim { trades, equity, signals: fired.len() }
}

/// The figures of a simulation, the keys of a backtest row. `ppy` annualises.
pub fn stats(sim: &Sim, close: &[f64], ppy: f64) -> Value {
    let n = sim.equity.len();
    let total = sim.equity.last().map(|e| e - 1.0);
    let years = n.saturating_sub(1) as f64 / ppy;
    let cagr = total.and_then(|t| crate::quant::cagr(t, years));
    let rets = crate::quant::returns(&sim.equity);
    let sd = crate::quant::stddev(&rets);
    let sharpe = (rets.len() > 1 && sd > 0.0).then(|| crate::quant::mean(&rets) / sd * ppy.sqrt());
    let mut peak = f64::MIN;
    let mut mdd = 0.0f64;
    for e in &sim.equity {
        peak = peak.max(*e);
        if peak > 0.0 {
            mdd = mdd.max(1.0 - e / peak);
        }
    }
    let wins: Vec<f64> = sim.trades.iter().map(|t| t.ret).filter(|r| *r > 0.0).collect();
    let losses: f64 = sim.trades.iter().map(|t| t.ret).filter(|r| *r < 0.0).map(f64::abs).sum();
    let trades = sim.trades.len();
    let buy_hold = match (close.first(), close.last()) {
        (Some(a), Some(b)) if *a > 0.0 => Some(b / a - 1.0),
        _ => None,
    };
    let held: usize = sim.trades.iter().map(|t| t.exit_bar.saturating_sub(t.entry_bar).max(1)).sum();
    let num = |x: Option<f64>| x.filter(|x| x.is_finite()).map(|x| json!(x)).unwrap_or(Value::Null);
    json!({
        "total_return": num(total),
        "cagr": num(cagr),
        "sharpe": num(sharpe),
        "max_drawdown": num(Some(mdd)),
        "trades": trades,
        "win_rate": if trades > 0 { json!(wins.len() as f64 / trades as f64) } else { Value::Null },
        "profit_factor": if losses > 0.0 { json!(wins.iter().sum::<f64>() / losses) } else { Value::Null },
        "buy_hold": num(buy_hold),
        "signals": sim.signals,
        "exposure": if n > 0 { json!(held as f64 / n as f64) } else { Value::Null },
        "closed_at_end": sim.trades.iter().filter(|t| t.reason == "end").count(),
        "exits": {
            "time": sim.trades.iter().filter(|t| t.reason == "time").count(),
            "stop": sim.trades.iter().filter(|t| t.reason == "stop").count(),
            "target": sim.trades.iter().filter(|t| t.reason == "target").count(),
            "end": sim.trades.iter().filter(|t| t.reason == "end").count(),
        },
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const FREE: Costs = Costs { fee_pct: 0.0, spread: 0.0, slippage: 0.0 };

    /// Bars where open, high and low are given per bar.
    fn run(rule: &Rule, o: &[f64], h: &[f64], l: &[f64], c: &[f64], costs: &Costs) -> Sim {
        let v = vec![1.0; c.len()];
        simulate(rule, &Bars { open: o, high: h, low: l, close: c, volume: &v, may_open: None }, costs)
    }

    fn big_down(hold: usize) -> Rule {
        Rule { long: true, condition: Condition::BigDown { pct: 0.05 }, hold, stop: None, target: None }
    }

    #[test]
    fn entry_at_the_next_open_exit_after_n_bars() {
        // Bar 1 closes 10 % down: the entry is bar 2's open (91), the exit bar 4's open (99).
        let c = [100.0, 90.0, 92.0, 95.0, 98.0, 97.0];
        let o = [100.0, 99.0, 91.0, 93.0, 99.0, 97.0];
        let sim = run(&big_down(2), &o, &c, &c, &c, &FREE);
        assert_eq!(sim.trades.len(), 1);
        let t = &sim.trades[0];
        assert_eq!((t.signal_bar, t.entry_bar, t.exit_bar, t.reason), (1, 2, 4, "time"));
        assert!((t.ret - (99.0 / 91.0 - 1.0)).abs() < 1e-12);
        // Marked to the closes while held, then the cash.
        assert!((sim.equity[2] - 92.0 / 91.0).abs() < 1e-12);
        assert!((sim.equity[3] - 95.0 / 91.0).abs() < 1e-12);
        assert!((sim.equity[5] - 99.0 / 91.0).abs() < 1e-12);
        assert_eq!(sim.equity[1], 1.0);
    }

    #[test]
    fn a_stop_fills_at_its_level_or_at_a_gapped_open_and_wins_over_the_target() {
        let c = [100.0, 90.0, 92.0, 80.0, 81.0];
        let o = [100.0, 99.0, 90.0, 85.0, 81.0];
        let h = [100.0, 99.0, 95.0, 86.0, 82.0];
        let l = [100.0, 89.0, 86.0, 79.0, 80.0];
        let mut r = big_down(3);
        r.stop = Some(0.05); // 85.5 from an entry at 90
        let sim = run(&r, &o, &h, &l, &c, &FREE);
        // Bar 2 trades down to 86, above the stop; bar 3 opens at 85, past it: filled at 85.
        assert_eq!((sim.trades[0].exit_bar, sim.trades[0].reason), (3, "stop"));
        assert!((sim.trades[0].exit - 85.0).abs() < 1e-12);
        // Within the bar: at the level.
        let l2 = [100.0, 89.0, 85.0, 79.0, 80.0];
        let sim = run(&r, &o, &h, &l2, &c, &FREE);
        assert_eq!(sim.trades[0].exit_bar, 2);
        assert!((sim.trades[0].exit - 85.5).abs() < 1e-12);
        // Both in one bar: the stop.
        r.target = Some(0.04); // 93.6
        let sim = run(&r, &o, &h, &l2, &c, &FREE);
        assert_eq!(sim.trades[0].reason, "stop");
    }

    #[test]
    fn a_short_mirrors_and_costs_worsen_each_fill() {
        let c = [100.0, 90.0, 92.0, 95.0, 98.0];
        let o = [100.0, 99.0, 91.0, 93.0, 99.0];
        let mut r = big_down(2);
        r.long = false;
        let sim = run(&r, &o, &c, &c, &c, &FREE);
        assert!((sim.trades[0].ret - (1.0 - 99.0 / 91.0)).abs() < 1e-12);
        let costs = Costs { fee_pct: 0.1, spread: 0.0, slippage: 0.01 };
        let sim = run(&big_down(2), &o, &c, &c, &c, &costs);
        let (entry, exit) = (91.0 * 1.01, 99.0 * 0.99);
        assert!((sim.trades[0].entry - entry).abs() < 1e-9);
        assert!((sim.trades[0].ret - (exit / entry - 1.0 - 0.001 - 0.001 * exit / entry)).abs() < 1e-12);
    }

    #[test]
    fn one_position_at_a_time_and_an_open_one_closes_at_the_end() {
        // Two big down closes in a row: the second fires while in the position.
        let c = [100.0, 90.0, 80.0, 82.0];
        let o = [100.0, 99.0, 89.0, 81.0];
        let sim = run(&big_down(5), &o, &c, &c, &c, &FREE);
        assert_eq!(sim.signals, 2);
        assert_eq!(sim.trades.len(), 1);
        assert_eq!((sim.trades[0].exit_bar, sim.trades[0].reason), (3, "end"));
        assert!((sim.trades[0].exit - 82.0).abs() < 1e-12);
    }

    #[test]
    fn a_signal_on_the_last_held_bar_is_not_traded() {
        // Hold 2. Bar 1 closes 10 % down: entry at bar 2's open (91), held bars 2 and 3, exit
        // at bar 4's open (99). Bar 3, the last held bar, also closes 10 % down: the position
        // is still open at that close, so it is not traded (no re-entry at bar 4's open). Bar
        // 4 closes 10 % down after the exit: traded, entry at bar 5's open.
        let c = [100.0, 90.0, 92.0, 82.0, 73.0, 75.0, 76.0, 77.0];
        let o = [100.0, 99.0, 91.0, 93.0, 99.0, 74.0, 75.0, 78.0];
        let sim = run(&big_down(2), &o, &c, &c, &c, &FREE);
        assert_eq!(sim.signals, 3);
        let bars: Vec<(usize, usize, usize)> = sim.trades.iter().map(|t| (t.signal_bar, t.entry_bar, t.exit_bar)).collect();
        assert_eq!(bars, vec![(1, 2, 4), (4, 5, 7)]);
        assert!((sim.trades[1].ret - (78.0 / 74.0 - 1.0)).abs() < 1e-12);
        // A stop fills inside its bar: that bar closes flat, a signal on it is traded.
        let c = [100.0, 90.0, 80.0, 82.0, 83.0];
        let o = [100.0, 99.0, 89.0, 81.0, 82.0];
        let l = [100.0, 89.0, 79.0, 80.0, 82.0];
        let mut r = big_down(3);
        r.stop = Some(0.05);
        let sim = run(&r, &o, &c, &l, &c, &FREE);
        assert_eq!((sim.trades[0].exit_bar, sim.trades[0].reason), (2, "stop"));
        assert_eq!((sim.trades[1].signal_bar, sim.trades[1].entry_bar), (2, 3));
    }

    #[test]
    fn the_figures_read_the_equity_and_the_trades() {
        let c = [100.0, 90.0, 92.0, 95.0, 98.0, 97.0];
        let o = [100.0, 99.0, 91.0, 93.0, 99.0, 97.0];
        let sim = run(&big_down(2), &o, &c, &c, &c, &FREE);
        let s = stats(&sim, &c, 252.0);
        assert!((s["total_return"].as_f64().unwrap() - (99.0 / 91.0 - 1.0)).abs() < 1e-12);
        assert_eq!(s["trades"], 1);
        assert_eq!(s["win_rate"], 1.0);
        assert!(s["profit_factor"].is_null(), "no loss: no profit factor");
        assert!((s["buy_hold"].as_f64().unwrap() - (-0.03)).abs() < 1e-12);
        assert_eq!(s["exits"]["time"], 1);
        assert!(Rule::parse(&json!({ "condition": { "kind": "big_down", "pct": 0.02 }, "hold": 0 })).is_err());
        let r = Rule::parse(&json!({ "direction": "short", "condition": { "kind": "rsi_below", "period": 14, "level": 30 }, "hold": 5, "stop": 0.03 })).unwrap();
        assert!(!r.long && r.stop == Some(0.03) && r.target.is_none());
    }
}
