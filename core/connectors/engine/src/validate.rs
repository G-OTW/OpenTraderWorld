//! Event invariants (spec Appendix B). Used by the conformance suite on every adapter, and
//! by the live pipeline to flag, not silently drop, what a venue gets wrong.

use otw_connector_model::{BookLevel, Candle, Envelope, Event, HistoryItems, Quote, Trade};

use crate::candles::bucket_start;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Violation {
    pub rule: &'static str,
    pub detail: String,
}

fn v(rule: &'static str, detail: impl Into<String>) -> Violation {
    Violation { rule, detail: detail.into() }
}

pub fn candle(c: &Candle) -> Vec<Violation> {
    let mut out = Vec::new();
    if c.low > c.open.min(c.close) || c.high < c.open.max(c.close) || c.low > c.high {
        out.push(v("candle.ohlc", format!("{} o{} h{} l{} c{}", c.open_ts, c.open, c.high, c.low, c.close)));
    }
    if c.volume.is_sign_negative() {
        out.push(v("candle.volume", format!("{} volume {}", c.open_ts, c.volume)));
    }
    if c.tf.fixed_secs().is_some() && !c.tf.is_session_shaped() && bucket_start(c.tf, c.open_ts) != Some(c.open_ts) {
        out.push(v("candle.aligned", format!("{} is not on a {} boundary", c.open_ts, c.tf)));
    }
    out
}

pub fn quote(q: &Quote) -> Vec<Violation> {
    let mut out = Vec::new();
    if q.bid > q.ask {
        out.push(v("quote.crossed", format!("bid {} > ask {}", q.bid, q.ask)));
    }
    if q.bid_qty.is_some_and(|x| x.is_sign_negative()) || q.ask_qty.is_some_and(|x| x.is_sign_negative()) {
        out.push(v("quote.qty", "negative size"));
    }
    out
}

pub fn trade(t: &Trade) -> Vec<Violation> {
    let mut out = Vec::new();
    if t.price.is_zero() || t.price.is_sign_negative() {
        out.push(v("trade.price", format!("price {}", t.price)));
    }
    if t.qty.is_zero() || t.qty.is_sign_negative() {
        out.push(v("trade.qty", format!("qty {}", t.qty)));
    }
    out
}

pub fn book_snapshot(bids: &[BookLevel], asks: &[BookLevel]) -> Vec<Violation> {
    let mut out = Vec::new();
    if bids.windows(2).any(|w| w[0].price <= w[1].price) {
        out.push(v("book.bids_order", "bids not strictly descending"));
    }
    if asks.windows(2).any(|w| w[0].price >= w[1].price) {
        out.push(v("book.asks_order", "asks not strictly ascending"));
    }
    if bids.iter().chain(asks).any(|l| l.qty.is_zero()) {
        out.push(v("book.zero_qty", "zero quantity in a snapshot"));
    }
    if let (Some(b), Some(a)) = (bids.first(), asks.first()) {
        if b.price >= a.price {
            out.push(v("book.crossed", format!("best bid {} >= best ask {}", b.price, a.price)));
        }
    }
    out
}

/// A history answer: each candle sound, sorted, no duplicate open time.
pub fn history(items: &HistoryItems) -> Vec<Violation> {
    let mut out = Vec::new();
    match items {
        HistoryItems::Candles(cs) => {
            for c in cs {
                out.extend(candle(c));
            }
            if cs.windows(2).any(|w| w[0].open_ts >= w[1].open_ts) {
                out.push(v("history.order", "candles not strictly increasing in time"));
            }
        }
        HistoryItems::Trades(ts) => {
            for t in ts {
                out.extend(trade(t));
            }
        }
    }
    out
}

/// Live events: the venue's stamp within five minutes of when we received it.
pub fn envelope(e: &Envelope) -> Vec<Violation> {
    let mut out = match &e.event {
        Event::Candle(c) => candle(c),
        Event::Quote(q) => quote(q),
        Event::Trade(t) => trade(t),
        Event::BookSnapshot { bids, asks, .. } => book_snapshot(bids, asks),
        Event::HistoryChunk { items, .. } => history(items),
        _ => Vec::new(),
    };
    let live = matches!(e.event, Event::Trade(_) | Event::Quote(_) | Event::BookDelta { .. } | Event::BookSnapshot { .. });
    if let (true, Some(x)) = (live, e.exchange_ts) {
        let skew = (x.nanos() - e.received_ts.nanos()).abs();
        if skew > 300_000_000_000 {
            out.push(v("time.skew", format!("exchange {} vs received {}", x, e.received_ts)));
        }
    }
    out
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;
    use otw_connector_model::{ConnectorId, Decimal, InstrumentId, Price, Qty, Timeframe, Timestamp};

    fn p(v: i64) -> Price {
        Price(Decimal::from(v))
    }

    fn q(v: i64) -> Qty {
        Qty(Decimal::from(v))
    }

    fn ts(s: i64) -> Timestamp {
        Timestamp::from_secs(s).unwrap()
    }

    fn inst() -> InstrumentId {
        InstrumentId::new("T", "X")
    }

    fn bar(open_ts: i64, o: i64, h: i64, l: i64, c: i64, vol: i64) -> Candle {
        Candle { instrument: inst(), tf: Timeframe::M1, open_ts: ts(open_ts), open: p(o), high: p(h), low: p(l), close: p(c), volume: q(vol), quote_volume: None, trades: None, is_final: true, adjusted: None, sides: None }
    }

    fn rules(v: &[Violation]) -> Vec<&'static str> {
        v.iter().map(|x| x.rule).collect()
    }

    fn lvl(price: i64, qty: i64) -> BookLevel {
        BookLevel { price: p(price), qty: q(qty) }
    }

    #[test]
    fn a_sound_candle_has_no_violation_and_each_break_is_named() {
        assert!(candle(&bar(60, 10, 12, 9, 11, 5)).is_empty());
        assert_eq!(rules(&candle(&bar(60, 10, 12, 11, 11, 5))), ["candle.ohlc"], "low above the open");
        assert_eq!(rules(&candle(&bar(60, 10, 10, 9, 11, 5))), ["candle.ohlc"], "high under the close");
        assert_eq!(rules(&candle(&bar(60, 10, 12, 9, 11, -1))), ["candle.volume"]);
        assert_eq!(rules(&candle(&bar(61, 10, 12, 9, 11, 5))), ["candle.aligned"], "61 s is not on a minute");
    }

    #[test]
    fn a_quote_must_not_be_crossed_or_carry_a_negative_size() {
        let mk = |bid, ask, bq: Option<i64>, aq: Option<i64>| Quote { instrument: inst(), bid: p(bid), ask: p(ask), bid_qty: bq.map(q), ask_qty: aq.map(q) };
        assert!(quote(&mk(10, 10, Some(1), Some(1))).is_empty(), "a locked quote is not crossed");
        assert_eq!(rules(&quote(&mk(11, 10, None, None))), ["quote.crossed"]);
        assert_eq!(rules(&quote(&mk(10, 11, Some(-1), None))), ["quote.qty"]);
        assert_eq!(rules(&quote(&mk(10, 11, None, Some(-2)))), ["quote.qty"]);
    }

    #[test]
    fn a_trade_needs_a_positive_price_and_size() {
        let mk = |pr, qt| Trade { instrument: inst(), id: None, price: p(pr), qty: q(qt), aggressor: None };
        assert!(trade(&mk(1, 1)).is_empty());
        assert_eq!(rules(&trade(&mk(0, 1))), ["trade.price"]);
        assert_eq!(rules(&trade(&mk(-5, 1))), ["trade.price"]);
        assert_eq!(rules(&trade(&mk(1, 0))), ["trade.qty"]);
        assert_eq!(rules(&trade(&mk(0, 0))), ["trade.price", "trade.qty"]);
    }

    #[test]
    fn a_book_snapshot_is_sorted_nonzero_and_not_crossed() {
        assert!(book_snapshot(&[lvl(10, 1), lvl(9, 2)], &[lvl(11, 1), lvl(12, 3)]).is_empty());
        assert!(book_snapshot(&[], &[]).is_empty());
        assert_eq!(rules(&book_snapshot(&[lvl(9, 1), lvl(10, 1)], &[lvl(11, 1)])), ["book.bids_order"]);
        assert_eq!(rules(&book_snapshot(&[lvl(10, 1)], &[lvl(12, 1), lvl(11, 1)])), ["book.asks_order"]);
        assert_eq!(rules(&book_snapshot(&[lvl(10, 1), lvl(10, 1)], &[lvl(11, 1)])), ["book.bids_order"], "equal prices are not strictly descending");
        assert_eq!(rules(&book_snapshot(&[lvl(10, 0)], &[lvl(11, 1)])), ["book.zero_qty"]);
        assert_eq!(rules(&book_snapshot(&[lvl(11, 1)], &[lvl(11, 1)])), ["book.crossed"], "best bid at the best ask");
    }

    #[test]
    fn a_history_answer_must_be_sorted_without_duplicates() {
        let ok = HistoryItems::Candles(vec![bar(60, 1, 2, 1, 2, 1), bar(120, 2, 3, 2, 3, 1)]);
        assert!(history(&ok).is_empty());
        let dup = HistoryItems::Candles(vec![bar(60, 1, 2, 1, 2, 1), bar(60, 1, 2, 1, 2, 1)]);
        assert_eq!(rules(&history(&dup)), ["history.order"]);
        let back = HistoryItems::Candles(vec![bar(120, 1, 2, 1, 2, 1), bar(60, 1, 2, 1, 2, 1)]);
        assert_eq!(rules(&history(&back)), ["history.order"]);
        let bad = HistoryItems::Candles(vec![bar(60, 1, 2, 3, 2, 1)]);
        assert_eq!(rules(&history(&bad)), ["candle.ohlc"], "each candle is checked too");
        let trades = HistoryItems::Trades(vec![Trade { instrument: inst(), id: None, price: p(0), qty: q(1), aggressor: None }]);
        assert_eq!(rules(&history(&trades)), ["trade.price"]);
    }

    fn env(event: Event, exchange: Option<i64>, received: i64) -> Envelope {
        Envelope { exchange_ts: exchange.map(ts), ..Envelope::new(ConnectorId("t".into()), None, ts(received), event) }
    }

    #[test]
    fn a_live_event_stamped_over_five_minutes_off_is_flagged_but_a_candle_never_is() {
        let t = Trade { instrument: inst(), id: None, price: p(1), qty: q(1), aggressor: None };
        assert!(envelope(&env(Event::Trade(t.clone()), Some(1000), 1000)).is_empty());
        assert!(envelope(&env(Event::Trade(t.clone()), Some(700), 1000)).is_empty(), "exactly 300 s is inside");
        assert_eq!(rules(&envelope(&env(Event::Trade(t.clone()), Some(699), 1000))), ["time.skew"]);
        assert_eq!(rules(&envelope(&env(Event::Trade(t.clone()), Some(1301), 1000))), ["time.skew"], "ahead of us counts too");
        assert!(envelope(&env(Event::Trade(t.clone()), None, 1000)).is_empty(), "no venue stamp, nothing to compare");
        // A candle's own timestamp is its open, not a live stamp.
        assert!(envelope(&env(Event::Candle(bar(60, 1, 2, 1, 2, 1)), Some(60), 100_000)).is_empty());
        // The payload is checked as well as the stamp.
        let bad = Trade { price: p(0), ..t };
        assert_eq!(rules(&envelope(&env(Event::Trade(bad), Some(1000), 1000))), ["trade.price"]);
    }
}
