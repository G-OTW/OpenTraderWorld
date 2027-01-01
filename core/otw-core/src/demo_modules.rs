//! Demo fixtures for Subscriptions, the Journal's longer history, the Scanner and Options,
//! loaded by `--seed-demo` (see [`crate::demo_seed`]) after the datasets landed.
//!
//! - Subscriptions: price history, usage ratings, a free trial, a cancelled service, a shared
//!   plan, payment cards, reminders and category budgets, so every panel has a reading.
//! - Journal: four more months of closed trades before the ones `demo_seed` writes, and a few
//!   advanced (scaled in and out, bracketed) positions, saved through the API's own path.
//! - Scanner: a universe over the stored datasets only (the demo scans nothing it would have
//!   to download), hives, signals, alerts, two boards. The board cache and the past hits are
//!   computed from the stored bars with the scanner's own evaluator, never written down.
//! - Options: saved strategies whose strikes and premiums come from the last stored close,
//!   priced with the builder's own model. An underlying without bars is left out.
//! - Trading Robots: a demo paper account and two robots on it (BTCUSDT 1h and ETHUSDT 15m,
//!   one instrument per robot on an account), one scaled down by a guard, one paused by one.
//!   Their round trips are walked from the stored bars (entry and exit at real closes, the
//!   paused robot's last three exits a little under them), never invented prices. Neither is armed, and neither ticks: the
//!   demo is for reading a robot's page, not for running one.
//!
//! - Lab: two example studies over the stored datasets, driven through the Lab's own routes.
//!   Every run is computed at seed time by the Quant endpoint its action names; the tables,
//!   pieces and reports are filled from those stored results. One study carries a finished
//!   agent run with one sub-agent and their feed (no provider runs, no usage is claimed).
//!
//! Everything here ships in the public repo: no secrets. Dates are relative to the seed run.

use anyhow::{Context, Result};
use serde_json::{json, Map, Value};
use sqlx::PgPool;
use time::{Date, Duration, Month, OffsetDateTime, Weekday};
use uuid::Uuid;

use otw_store::histdata::{self as hist_store, Bar};
use otw_store::journal::{self, TradeInput};
use otw_store::scanner::{self as scan_store, AlertInput, ItemInput, ViewInput};

use crate::demo_prices::{tick, Open, Prices, Story};
use crate::options::pricing::{Model, Style};
use crate::scanner::eval::{self, Compiled, Library};
use crate::scanner::Ohlcv;

pub async fn seed(pool: &PgPool, prices: &Prices) -> Result<()> {
    subscriptions(pool).await?;
    journal_history(pool, prices).await?;
    advanced_trades(pool, prices).await?;
    scanner(pool).await?;
    options(pool).await?;
    robots(pool).await?;
    lab(pool).await?;
    println!("subscriptions, journal, scanner, options, robots, lab: demo data seeded");
    Ok(())
}

// ── Subscriptions ────────────────────────────────────────────────────────────

/// One statement per query (sqlx prepared statements are single-statement).
const SUBSCRIPTIONS: &[&str] = &[
    // A few more services: a weekly and a quarterly cadence, a plan split with a desk
    // partner, and a free trial that turns into a bill in four days.
    "INSERT INTO subscriptions (id, name, platform, url, price, currency, frequency, category, started_on) VALUES
       (gen_random_uuid(), 'Benzinga Pro', 'Benzinga', 'https://benzinga.com',
        147.00, 'USD', 'monthly', 'News', current_date - 75),
       (gen_random_uuid(), 'Barron''s Digital', 'Barron''s', NULL,
        4.99, 'USD', 'weekly', 'News', current_date - 120),
       (gen_random_uuid(), 'Quiver Quant', 'Quiver', NULL,
        75.00, 'USD', 'quarterly', 'Alternative data', current_date - 200),
       (gen_random_uuid(), 'Finviz Elite', 'Finviz', 'https://finviz.com',
        39.50, 'USD', 'monthly', 'Research', current_date - 10)",
    "UPDATE subscriptions SET trial_end = current_date + 4, remind_days = 2 WHERE name = 'Finviz Elite'",
    "UPDATE subscriptions SET my_share_pct = 50, payment_method = 'Amex 1009',
            card_expiry = to_char(current_date + 30, 'YYYY-MM')
     WHERE name = 'Benzinga Pro'",
    // The cancelled tool keeps its history up to the day it ended.
    "UPDATE subscriptions SET ended_at = current_date - 75 WHERE name = 'Old backtesting tool'",
    // Payment methods, reminders and the yearly price a monthly plan could switch to.
    "UPDATE subscriptions SET payment_method = 'Visa 4242', card_expiry = to_char(current_date + 30, 'YYYY-MM'),
            remind_days = 3, yearly_price = 599.40
     WHERE name = 'TradingView Premium'",
    "UPDATE subscriptions SET payment_method = 'IBKR account' WHERE name = 'Interactive Brokers market data'",
    "UPDATE subscriptions SET payment_method = 'Visa 4242', card_expiry = to_char(current_date + 30, 'YYYY-MM'),
            remind_days = 7
     WHERE name = 'Koyfin Plus'",
    "UPDATE subscriptions SET payment_method = 'Mastercard 5100', card_expiry = '2028-09', yearly_price = 390.00
     WHERE name = 'Financial Times'",
    "UPDATE subscriptions SET payment_method = 'SEPA direct debit', remind_days = 2 WHERE name = 'VPS — strategy runner'",
    "UPDATE subscriptions SET payment_method = 'Visa 4242', card_expiry = to_char(current_date + 30, 'YYYY-MM'),
            yearly_price = 96.00
     WHERE name = 'Notion'",
    "UPDATE subscriptions SET payment_method = 'PayPal' WHERE name IN ('Substack — macro letter', 'Barron''s Digital', 'Quiver Quant')",
    // Price history: four services were repriced. The rest start with the price they hold.
    "INSERT INTO subscription_prices (subscription_id, price, currency, effective_from)
     SELECT s.id, p.price, s.currency, s.started_on + p.after_days
     FROM subscriptions s
     JOIN (VALUES ('TradingView Premium', 49.95, 0), ('TradingView Premium', 59.95, 240),
                  ('Koyfin Plus', 396.00, 0), ('Koyfin Plus', 468.00, 190),
                  ('Notion', 8.00, 0), ('Notion', 10.00, 260),
                  ('Financial Times', 35.00, 0), ('Financial Times', 39.00, 90))
       AS p(name, price, after_days) ON p.name = s.name",
    "INSERT INTO subscription_prices (subscription_id, price, currency, effective_from)
     SELECT s.id, s.price, s.currency, COALESCE(s.started_on, current_date)
     FROM subscriptions s
     WHERE NOT EXISTS (SELECT 1 FROM subscription_prices p WHERE p.subscription_id = s.id)",
    // Quarterly usage ratings: the charting tool earns its price, the research stack is
    // sliding, the newsletter is the one to cut.
    "INSERT INTO subscription_ratings (subscription_id, rated_at, score)
     SELECT s.id, current_date - r.days_ago, r.score
     FROM subscriptions s
     JOIN (VALUES ('TradingView Premium', 185, 5), ('TradingView Premium', 95, 5), ('TradingView Premium', 6, 5),
                  ('Interactive Brokers market data', 95, 4), ('Interactive Brokers market data', 6, 4),
                  ('Koyfin Plus', 185, 4), ('Koyfin Plus', 95, 3), ('Koyfin Plus', 6, 2),
                  ('Financial Times', 95, 3), ('Financial Times', 6, 2),
                  ('VPS — strategy runner', 95, 5), ('VPS — strategy runner', 6, 5),
                  ('Notion', 185, 3), ('Notion', 6, 3),
                  ('Substack — macro letter', 60, 2), ('Substack — macro letter', 6, 1),
                  ('Benzinga Pro', 6, 4),
                  ('Barron''s Digital', 30, 3),
                  ('Quiver Quant', 95, 4), ('Quiver Quant', 6, 3),
                  ('Old backtesting tool', 200, 2))
       AS r(name, days_ago, score) ON r.name = s.name",
    // Monthly caps per category: Research is over, the rest have room.
    "UPDATE subscription_settings SET category_budgets =
       '{\"Research\": 80, \"News\": 150, \"Charting\": 70, \"Market data\": 25, \"Infrastructure\": 25}'::jsonb
     WHERE id = TRUE",
];

async fn subscriptions(pool: &PgPool) -> Result<()> {
    for sql in SUBSCRIPTIONS {
        sqlx::query(*sql).execute(pool).await.with_context(|| format!("subscriptions: {sql}"))?;
    }
    Ok(())
}

// ── Journal ──────────────────────────────────────────────────────────────────

/// Four more months of closed trades, before the two `demo_seed` writes: the calendar, the
/// monthly breakdown and the equity curve then span half a year, with one bad month in it.
async fn journal_history(pool: &PgPool, prices: &Prices) -> Result<()> {
    // The account opens before the first trade.
    sqlx::query("UPDATE journal_capital_events SET occurred_at = now() - interval '200 days' WHERE kind = 'initial'")
        .execute(pool)
        .await?;
    sqlx::query(
        "INSERT INTO journal_capital_events (id, category_id, kind, amount, note, occurred_at)
         SELECT gen_random_uuid(), id, 'refill', 2500, 'Quarterly top-up', now() - interval '105 days'
         FROM journal_categories WHERE is_default",
    )
    .execute(pool)
    .await?;

    // (ticker, class, side, days_ago_entry, days_held, entry, exit, qty, fees, currency,
    //  strategy, signal, feedback, planned stop, tags)
    let trades: &[(&str, &str, &str, i32, i32, f64, f64, f64, f64, &str, &str, &str, &str, f64, &str)] = &[
        ("MSFT", "stock", "long", 182, 6, 468.20, 481.90, 10.0, 1.5, "USD", "Breakout", "Range break", "First trade of the half: small size, clean break.", 461.00, "Followed the plan"),
        ("BTC-USD", "crypto", "long", 176, 5, 96_400.0, 101_200.0, 0.12, 12.0, "USD", "Breakout", "Volume surge", "Rode the weekend squeeze, trailed the stop under each higher low.", 93_800.0, "Followed the plan,Breakout continuation"),
        ("TSLA", "stock", "long", 170, 2, 341.60, 329.40, 12.0, 1.5, "USD", "Breakout", "Range break", "Chased the open; the break never held.", 333.00, "Moved my stop"),
        ("SAP.DE", "stock", "long", 165, 9, 241.80, 252.30, 30.0, 4.0, "EUR", "Breakout", "Range break", "Patient hold through earnings drift.", 236.50, "Followed the plan"),
        ("EURUSD", "forex", "long", 160, 3, 1.0712, 1.0786, 50_000.0, 4.0, "USD", "Mean reversion", "RSI extreme", "Bought the washout after the ECB minutes.", 1.0668, "Followed the plan"),
        ("AAPL", "stock", "short", 154, 2, 238.10, 233.40, 15.0, 1.5, "USD", "Mean reversion", "RSI extreme", "Faded the event pop, covered at the gap fill.", 241.50, "Followed the plan"),
        ("ETH-USD", "crypto", "long", 149, 4, 3_480.0, 3_655.0, 1.5, 8.0, "USD", "Breakout", "Volume surge", "Followed BTC strength, waited for the retest.", 3_390.0, "Followed the plan,Breakout continuation"),
        ("NVDA", "stock", "long", 143, 3, 158.40, 154.10, 25.0, 1.5, "USD", "Mean reversion", "VWAP fade", "Bought a dip that kept dipping; out at the stop.", 154.20, "Followed the plan"),
        ("SPY", "etf", "long", 138, 1, 602.30, 606.80, 15.0, 1.5, "USD", "Mean reversion", "VWAP fade", "Morning flush into VWAP reclaim.", 599.50, "Followed the plan"),
        // The bad month: revenge trading after a stop-out, then a forced break.
        ("META", "stock", "long", 131, 1, 712.40, 698.60, 8.0, 1.5, "USD", "Breakout", "Range break", "Bought the high of the day, no confirmation.", 704.00, "Moved my stop"),
        ("META", "stock", "short", 130, 1, 699.10, 708.80, 8.0, 1.5, "USD", "Mean reversion", "RSI extreme", "Flipped short out of frustration. Pure revenge.", 705.00, "Overtraded,Moved my stop"),
        ("AMD", "stock", "long", 129, 1, 166.30, 161.90, 30.0, 1.5, "USD", "Breakout", "Volume surge", "Third trade of the day with no setup.", 163.00, "Overtraded"),
        ("SOL-USD", "crypto", "long", 127, 2, 189.40, 178.20, 10.0, 6.0, "USD", "Breakout", "Volume surge", "Size too big after two losers. Took a day off after this.", 183.00, "Overtraded,Moved my stop"),
        ("QQQ", "etf", "short", 120, 2, 548.90, 551.30, 10.0, 1.5, "USD", "Mean reversion", "RSI extreme", "Back from the break, half size; small scratch.", 553.00, "Followed the plan"),
        ("AIR.PA", "stock", "long", 114, 6, 161.40, 169.80, 25.0, 4.0, "EUR", "Breakout", "Range break", "Weekly range break, sector tailwind from the order book.", 157.80, "Followed the plan,Breakout continuation"),
        ("GOOGL", "stock", "long", 108, 4, 176.30, 182.60, 25.0, 1.5, "USD", "Breakout", "Volume surge", "Volume came in on the second push, held to target.", 173.10, "Followed the plan"),
        ("GBPUSD", "forex", "short", 101, 2, 1.2788, 1.2731, 40_000.0, 3.5, "USD", "Mean reversion", "RSI extreme", "Faded the London high; target at prior close.", 1.2825, "Followed the plan"),
        ("AMZN", "stock", "long", 96, 3, 204.70, 202.10, 20.0, 1.5, "USD", "Breakout", "Range break", "Took profit too soon, then it ran another 4%.", 200.90, "Exited early"),
        ("BTC-USD", "crypto", "short", 90, 2, 108_900.0, 105_300.0, 0.08, 12.0, "USD", "Mean reversion", "RSI extreme", "Funding was hot; faded the spike into the weekly level.", 111_200.0, "Followed the plan"),
        ("ASML.AS", "stock", "long", 84, 5, 872.40, 903.60, 8.0, 3.0, "EUR", "Breakout", "Volume surge", "Semis led the tape, clean continuation.", 858.00, "Followed the plan,Breakout continuation"),
        ("NFLX", "stock", "short", 78, 1, 1_212.40, 1_196.80, 5.0, 1.5, "USD", "Mean reversion", "VWAP fade", "Sold the overextended gap, covered at VWAP.", 1_226.00, "Followed the plan"),
        ("XAUUSD", "forex", "long", 72, 4, 3_318.0, 3_362.0, 5.0, 4.0, "USD", "Breakout", "Range break", "Gold broke the month range on the dollar slide.", 3_296.0, "Followed the plan"),
    ];
    for t in trades {
        let story = Story { days_ago: t.3, held: t.4, entry: t.5, exit: t.6, qty: t.7, stop: t.13 };
        // The bad month is one streak: each trade answers the one before it.
        let m = if (127..=131).contains(&t.3) { prices.closed_on_its_day(t.0, story) } else { prices.closed(t.0, story) };
        let (id,): (Uuid,) = sqlx::query_as(
            "INSERT INTO journal_trades
               (id, category_id, strategy_id, ticker, asset_class, side,
                entry_at, exit_at, entry_price, exit_price, quantity, fees, currency,
                signal_name, feedback, stop_price)
             SELECT gen_random_uuid(),
                    CASE WHEN $2 = 'crypto' THEN (SELECT id FROM journal_categories WHERE name = 'Crypto')
                         ELSE (SELECT id FROM journal_categories WHERE is_default) END,
                    (SELECT id FROM journal_strategies WHERE name = $10),
                    $1, $2, $3,
                    now() - make_interval(days => $4),
                    now() - make_interval(days => $4 - $5),
                    $6, $7, $8, $9, $11, $12, $13, $14
             RETURNING id",
        )
        .bind(t.0)
        .bind(t.1)
        .bind(t.2)
        .bind(m.days_ago)
        .bind(m.held)
        .bind(m.entry)
        .bind(m.exit)
        .bind(m.qty)
        .bind(t.8)
        .bind(t.10)
        .bind(t.9)
        .bind(t.11)
        .bind(t.12)
        .bind(m.stop)
        .fetch_one(pool)
        .await
        .with_context(|| format!("journal trade {}", t.0))?;
        if !t.14.is_empty() {
            sqlx::query(
                "INSERT INTO journal_trade_tags (trade_id, tag_id)
                 SELECT $1, id FROM journal_tags WHERE name = ANY(string_to_array($2, ','))
                 ON CONFLICT DO NOTHING",
            )
            .bind(id)
            .bind(t.14)
            .execute(pool)
            .await?;
        }
    }
    Ok(())
}

fn rfc3339(t: OffsetDateTime) -> String {
    t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

/// Positions built in several fills: a pyramided long, a short scaled out by a take-profit
/// bracket, and one still open with a partial exit. Saved like the trade form saves them,
/// so the triggered bracket folds into an exit leg exactly as it would on the API.
async fn advanced_trades(pool: &PgPool, prices: &Prices) -> Result<()> {
    let now = OffsetDateTime::now_utc();
    let ago = |d: i32| rfc3339(now - Duration::days(d as i64));
    // The three stories on the real market. A closed one's fills in between are on the way from
    // its entry to its exit, as told; the open one's are at their day's close.
    let between = |t: &Story, part: f64| tick(t.entry + (t.exit - t.entry) * part);
    let nvda = prices.closed("NVDA", Story { days_ago: 66, held: 8, entry: 171.20, exit: 186.90, qty: 20.0, stop: 166.80 });
    let btc = prices.closed("BTC-USD", Story { days_ago: 46, held: 3, entry: 112_400.0, exit: 107_900.0, qty: 0.2, stop: 115_600.0 });
    let btc_half = (btc.qty / 2.0 * 1e4).round() / 1e4;
    let msft = prices.open("MSFT", true, 9, Open { entry: 506.40, qty: 6.0, stop: 503.00 });
    let msft_on = |days_ago: i32, otherwise: f64| tick(prices.at("MSFT", days_ago).unwrap_or(otherwise));
    let msft_target = tick(prices.range("MSFT", 9).map_or(538.00, |(_, high)| high * 1.03));
    let default_cat: (Uuid,) = sqlx::query_as("SELECT id FROM journal_categories WHERE is_default").fetch_one(pool).await?;
    let crypto_cat: (Uuid,) = sqlx::query_as("SELECT id FROM journal_categories WHERE name = 'Crypto'").fetch_one(pool).await?;
    let strategy = |name: &'static str| async move {
        sqlx::query_as::<_, (Uuid,)>("SELECT id FROM journal_strategies WHERE name = $1")
            .bind(name)
            .fetch_optional(pool)
            .await
            .map(|r| r.map(|r| r.0))
    };
    let tags = |names: &'static [&'static str]| async move {
        sqlx::query_as::<_, (Uuid,)>("SELECT id FROM journal_tags WHERE name = ANY($1)")
            .bind(names)
            .fetch_all(pool)
            .await
            .map(|v| v.into_iter().map(|r| r.0).collect::<Vec<_>>())
    };

    let rows = vec![
        json!({
            "category_id": default_cat.0,
            "strategy_id": strategy("Breakout").await?,
            "ticker": "NVDA", "asset_class": "stock", "side": "long", "currency": "USD",
            "entry_at": ago(nvda.days_ago), "exit_at": ago(nvda.days_ago - nvda.held),
            "signal_name": "Range break",
            "feedback": "Added on the retest, scaled out into strength. Second half ran to the measured move.",
            "advanced": true, "cost_basis_method": "fifo",
            "entries": [
                { "id": "e1", "price": nvda.entry, "qty": nvda.qty, "at": ago(nvda.days_ago), "fees": 1.5, "signal": "Range break" },
                { "id": "e2", "price": between(&nvda, 0.22), "qty": 15, "at": ago(nvda.days_ago - 2), "fees": 1.5, "signal": "Volume surge" }
            ],
            "exits": [
                { "id": "x1", "price": between(&nvda, 0.64), "qty": nvda.qty, "at": ago(nvda.days_ago - nvda.held + 3), "fees": 1.5 },
                { "id": "x2", "price": nvda.exit, "qty": 15, "at": ago(nvda.days_ago - nvda.held), "fees": 1.5 }
            ],
            "brackets": [
                { "id": "b1", "kind": "sl", "price": nvda.stop, "triggered": false, "note": "Under the range" }
            ],
            "tags": tags(&["Followed the plan", "Breakout continuation"]).await?,
        }),
        json!({
            "category_id": crypto_cat.0,
            "strategy_id": strategy("Mean reversion").await?,
            "ticker": "BTC-USD", "asset_class": "crypto", "side": "short", "currency": "USD",
            "entry_at": ago(btc.days_ago), "exit_at": ago(btc.days_ago - btc.held),
            "signal_name": "RSI extreme",
            "feedback": "Half off at the first target by bracket, the rest covered by hand at the weekly level.",
            "advanced": true, "cost_basis_method": "avg",
            "entries": [
                { "id": "e1", "price": btc.entry, "qty": btc_half * 2.0, "at": ago(btc.days_ago), "fees": 12.0, "signal": "RSI extreme" }
            ],
            "exits": [
                { "id": "x1", "price": btc.exit, "qty": btc_half, "at": ago(btc.days_ago - btc.held), "fees": 12.0 }
            ],
            "brackets": [
                { "id": "b1", "kind": "tp", "price": between(&btc, 0.64), "qty": btc_half, "at": ago(btc.days_ago - btc.held + 1), "triggered": true },
                { "id": "b2", "kind": "sl", "price": btc.stop, "triggered": false }
            ],
            "tags": tags(&["Followed the plan"]).await?,
        }),
        // Still open: two entries, a third taken off, the stop under the second entry.
        json!({
            "category_id": default_cat.0,
            "strategy_id": strategy("Breakout").await?,
            "ticker": "MSFT", "asset_class": "stock", "side": "long", "currency": "USD",
            "entry_at": ago(9),
            "signal_name": "Range break",
            "advanced": true, "cost_basis_method": "avg",
            "entries": [
                { "id": "e1", "price": msft.entry, "qty": 6, "at": ago(9), "fees": 1.5, "signal": "Range break" },
                { "id": "e2", "price": msft_on(7, 512.10), "qty": 6, "at": ago(7), "fees": 1.5, "signal": "Volume surge" }
            ],
            "exits": [
                { "id": "x1", "price": msft_on(3, 521.80), "qty": 4, "at": ago(3), "fees": 1.5 }
            ],
            "brackets": [
                { "id": "b1", "kind": "sl", "price": msft.stop, "triggered": false },
                { "id": "b2", "kind": "tp", "price": msft_target, "qty": 8, "triggered": false }
            ],
        }),
    ];
    for row in rows {
        let mut input: TradeInput = serde_json::from_value(row).context("demo advanced trade")?;
        input.normalize(None);
        journal::add_trade(pool, &input).await?;
    }
    Ok(())
}

// ── Scanner ──────────────────────────────────────────────────────────────────

/// Extra instruments for the scanner universe (and the options spots): (provider,
/// asset_type, ticker, timeframe, days back). Downloaded like the base datasets.
const SCANNER_DATASETS: &[(&str, &str, &str, &str, i64)] = &[
    ("binance", "crypto", "SOLUSDT", "1h", 120),
    ("binance", "crypto", "XRPUSDT", "1h", 120),
    ("binance", "crypto", "BNBUSDT", "1h", 120),
    ("binance", "crypto", "DOGEUSDT", "1h", 120),
    ("yahoo", "equity", "MSFT", "1d", 730),
    ("yahoo", "equity", "TSLA", "1d", 730),
    ("yahoo", "equity", "AMZN", "1d", 730),
    ("yahoo", "equity", "META", "1d", 730),
    ("yahoo", "equity", "GOOGL", "1d", 730),
    ("yahoo", "equity", "SPY", "1d", 730),
    ("yahoo", "equity", "QQQ", "1d", 730),
];

/// (hive, color, [(provider, asset_type, ticker, timeframe, label)])
const HIVES: &[(&str, &str, &[(&str, &str, &str, &str, &str)])] = &[
    (
        "Crypto majors",
        "chart-3",
        &[
            ("binance", "crypto", "BTCUSDT", "1h", "Bitcoin"),
            ("binance", "crypto", "ETHUSDT", "15m", "Ether"),
            ("binance", "crypto", "SOLUSDT", "1h", "Solana"),
            ("binance", "crypto", "XRPUSDT", "1h", "XRP"),
            ("binance", "crypto", "BNBUSDT", "1h", "BNB"),
            ("binance", "crypto", "DOGEUSDT", "1h", "Dogecoin"),
        ],
    ),
    (
        "US mega caps",
        "chart-1",
        &[
            ("yahoo", "equity", "NVDA", "1h", "NVIDIA"),
            ("yahoo", "equity", "AAPL", "1d", "Apple"),
            ("yahoo", "equity", "MSFT", "1d", "Microsoft"),
            ("yahoo", "equity", "TSLA", "1d", "Tesla"),
            ("yahoo", "equity", "AMZN", "1d", "Amazon"),
            ("yahoo", "equity", "META", "1d", "Meta"),
            ("yahoo", "equity", "GOOGL", "1d", "Alphabet"),
        ],
    ),
    (
        "Index ETFs",
        "chart-5",
        &[("yahoo", "equity", "SPY", "1d", "S&P 500"), ("yahoo", "equity", "QQQ", "1d", "Nasdaq 100")],
    ),
];

/// (name, builder, config, color)
const SIGNALS: &[(&str, &str, &str, &str)] = &[
    ("Volume spike x2", "event", r#"{"kind":"volume_spike","factor":2.0,"period":20}"#, "chart-2"),
    ("Gap 2%", "event", r#"{"kind":"gap","pct":2.0,"direction":"either"}"#, "chart-4"),
    ("New 50-bar high", "event", r#"{"kind":"new_high","bars":50}"#, "chart-1"),
    ("Move 3% in 5 bars", "event", r#"{"kind":"move","pct":3.0,"bars":5,"direction":"either"}"#, "chart-6"),
    ("Range expansion", "event", r#"{"kind":"range_expansion","factor":1.8,"period":14}"#, "chart-7"),
    ("20-bar breakout up", "pattern", r#"{"kind":"breakout","bars":20,"direction":"up"}"#, "chart-3"),
    ("Bullish engulfing", "pattern", r#"{"kind":"engulfing","direction":"up"}"#, "chart-5"),
    ("Inside bar", "pattern", r#"{"kind":"inside_bar"}"#, "chart-8"),
    ("Tight 10-bar range", "pattern", r#"{"kind":"consolidation","bars":10,"max_range_pct":4.0}"#, "chart-2"),
    (
        "RSI oversold",
        "signal",
        r#"{"logic":"all","conditions":[{"left":{"kind":"indicator","indicator":"rsi","period":14},"op":"below","right":{"kind":"const","value":30}}]}"#,
        "chart-4",
    ),
    (
        "Above 50 SMA",
        "signal",
        r#"{"logic":"all","conditions":[{"left":{"kind":"price","field":"close"},"op":"above","right":{"kind":"indicator","indicator":"sma","period":50}}]}"#,
        "chart-1",
    ),
];

/// (name, enabled, target hive or "item:<ticker>", signals, notify, cooldown seconds)
const ALERTS: &[(&str, bool, &str, &[&str], &str, i32)] = &[
    ("Crypto volume spike", true, "Crypto majors", &["Volume spike x2"], "digest", 4 * 3600),
    ("Breakout on volume", true, "US mega caps", &["20-bar breakout up", "Volume spike x2"], "digest", 0),
    ("Oversold, buyers stepping in", true, "US mega caps", &["RSI oversold", "Bullish engulfing"], "per_hit", 0),
    ("Index gap", true, "Index ETFs", &["Gap 2%"], "per_hit", 0),
    ("Bitcoin new high", true, "item:BTCUSDT", &["New 50-bar high"], "per_hit", 6 * 3600),
    ("Trend + range expansion", true, "US mega caps", &["Above 50 SMA", "Range expansion"], "digest", 0),
    ("Squeeze watch", false, "Crypto majors", &["Inside bar", "Tight 10-bar range"], "digest", 0),
];

/// How far back the seeded hits go, and the most kept per (alert, item).
const HIT_DAYS: i64 = 30;
const HITS_PER_PAIR: usize = 12;
const BARS_READ: i64 = 1500;

async fn scanner(pool: &PgPool) -> Result<()> {
    // The scan reads through the broker like the chart: the same two keyless providers.
    sqlx::query(
        "INSERT INTO connector_modules (connector_id, module)
         SELECT c.id, 'scanner' FROM histdata_connectors c
         WHERE c.provider IN ('binance', 'yahoo')
         ON CONFLICT DO NOTHING",
    )
    .execute(pool)
    .await?;

    for (provider, asset_type, ticker, timeframe, days) in SCANNER_DATASETS {
        match crate::demo_seed::one_dataset(pool, provider, asset_type, ticker, timeframe, *days).await {
            Ok(n) => println!("dataset {ticker} {timeframe}: {n} bars"),
            Err(e) => eprintln!("dataset {ticker} {timeframe}: skipped ({e:#})"),
        }
    }

    // Signals first: the cache's signal state and the hits are judged with them.
    let lib = Library::default();
    let mut signals: Vec<(String, Compiled)> = Vec::new();
    for (name, builder, config, color) in SIGNALS {
        let config: Value = serde_json::from_str(config).with_context(|| format!("signal {name}"))?;
        let spec = eval::parse(builder, &config).map_err(|e| anyhow::anyhow!("signal {name}: {e}"))?;
        spec.validate().map_err(|e| anyhow::anyhow!("signal {name}: {e}"))?;
        let row = scan_store::create_signal(pool, name, builder, &config, color).await?;
        let compiled = Compiled::new(row.id, name, spec, &lib).map_err(|e| anyhow::anyhow!("signal {name}: {e}"))?;
        signals.push((name.to_string(), compiled));
    }
    let signal = |name: &str| signals.iter().find(|(n, _)| n == name).map(|(_, c)| c);

    // Items and hives. An instrument whose download was skipped is left out.
    struct Seeded {
        id: Uuid,
        ticker: String,
        tf: i64,
        bars: Ohlcv,
    }
    let now = OffsetDateTime::now_utc();
    let mut items: Vec<Seeded> = Vec::new();
    let mut hives: Vec<(String, Uuid, Vec<usize>)> = Vec::new();
    for (hive_name, color, members) in HIVES {
        let hive = scan_store::create_hive(pool, hive_name, color).await?;
        let mut ids = Vec::new();
        let mut idx = Vec::new();
        for (provider, asset_type, ticker, timeframe, label) in *members {
            let Some(d) = hist_store::find_dataset(pool, provider, asset_type, ticker, timeframe).await? else {
                eprintln!("scanner item {ticker} {timeframe}: no stored bars, left out");
                continue;
            };
            let tf = crate::histdata::timeframe_secs(timeframe)?;
            let bars: Vec<Bar> = hist_store::read_bars(pool, d.id, None, None, BARS_READ).await?;
            let closed = crate::histviz_alerts::closed_bars(&bars, tf, now);
            let s = Ohlcv::of(&closed);
            let item = scan_store::create_item(
                pool,
                ItemInput {
                    provider,
                    asset_type,
                    ticker,
                    timeframe,
                    connector_id: None,
                    label,
                    color: "",
                },
            )
            .await?;
            scan_store::save_item_cache(pool, item.id, &eval::cache_of(&s, tf)).await?;
            let mut state = Map::new();
            for (_, c) in &signals {
                let held = c.judge(&s, tf, None).last().copied().unwrap_or(false);
                state.insert(c.id.to_string(), json!(held));
            }
            scan_store::merge_signal_state(pool, item.id, &Value::Object(state)).await?;
            ids.push(item.id);
            idx.push(items.len());
            items.push(Seeded { id: item.id, ticker: ticker.to_string(), tf, bars: s });
        }
        scan_store::set_hive_items(pool, hive.id, &ids).await?;
        hives.push((hive_name.to_string(), hive.id, idx));
    }
    let hive = |name: &str| hives.iter().find(|(n, _, _)| n == name);

    // Alerts, and the hits they would have recorded over the last month of stored bars.
    let since = now - Duration::days(HIT_DAYS);
    let mut hit_count = 0usize;
    for (name, enabled, target, signal_names, notify, cooldown) in ALERTS {
        let compiled: Vec<&Compiled> = signal_names.iter().filter_map(|n| signal(n)).collect();
        if compiled.len() != signal_names.len() {
            anyhow::bail!("scanner alert {name}: names a signal the seed does not define");
        }
        let (kind, target_id, members): (&str, Uuid, Vec<usize>) = match target.strip_prefix("item:") {
            Some(ticker) => match items.iter().position(|i| i.ticker == ticker) {
                Some(p) => ("item", items[p].id, vec![p]),
                None => continue,
            },
            None => match hive(target) {
                Some((_, id, idx)) => ("hive", *id, idx.clone()),
                None => continue,
            },
        };
        let signal_ids: Vec<Uuid> = compiled.iter().map(|c| c.id).collect();
        let alert = scan_store::create_alert(
            pool,
            AlertInput {
                name,
                enabled: *enabled,
                target_kind: kind,
                target_id,
                signal_ids: &signal_ids,
                notify,
                channels: &json!([]),
                cooldown_secs: *cooldown,
            },
        )
        .await?;
        if !enabled {
            continue;
        }
        sqlx::query("UPDATE scanner_alerts SET last_run_at = now() WHERE id = $1")
            .bind(alert.id)
            .execute(pool)
            .await?;
        for &p in &members {
            let it = &items[p];
            let held = eval::held_bars(&compiled, &it.bars, it.tf, None);
            let mut last_hit: Option<OffsetDateTime> = None;
            let mut picked = Vec::new();
            for i in held {
                let ts = it.bars.ts[i];
                if ts < since || !eval::cooldown_allows(last_hit, ts, *cooldown) {
                    continue;
                }
                last_hit = Some(ts);
                picked.push(i);
            }
            for &i in picked.iter().rev().take(HITS_PER_PAIR) {
                let prefix = prefix(&it.bars, i);
                let Some(v) = eval::verdict(&compiled, &prefix, it.tf, None) else { continue };
                let at = v.bar_ts + Duration::seconds(it.tf);
                sqlx::query(
                    "INSERT INTO scanner_hits (alert_id, item_id, bar_ts, \"values\", notified_at, created_at)
                     VALUES ($1, $2, $3, $4, $5, $5)
                     ON CONFLICT ON CONSTRAINT scanner_hits_once DO NOTHING",
                )
                .bind(alert.id)
                .bind(it.id)
                .bind(v.bar_ts)
                .bind(&v.values)
                .bind(at)
                .execute(pool)
                .await?;
                hit_count += 1;
            }
        }
    }

    // Two boards: the overview, and a momentum board colored by volume and by a signal.
    let main = scan_store::create_board(pool, "Overview", Some(0)).await?;
    let momentum = scan_store::create_board(pool, "Momentum", Some(1)).await?;
    let above_sma = signal("Above 50 SMA").map(|c| format!("signal:{}", c.id));
    let views: Vec<(Uuid, &str, &str, &str, Value, Value)> = vec![
        (main.id, "Crypto heat", "honeycomb", "Crypto majors", json!({"metric": "change_pct"}), json!({"size": "m", "sort": "change_pct"})),
        (main.id, "Mega caps", "grid", "US mega caps", json!({"metric": "change_pct"}), json!({"size": "l", "sort": "ticker"})),
        (main.id, "Index ETFs", "lines", "Index ETFs", json!({"metric": "change_pct"}), json!({"size": "m", "sort": "ticker"})),
        (momentum.id, "Crypto lines", "lines", "Crypto majors", json!({"metric": "change_pct"}), json!({"size": "s", "sort": "ticker"})),
        (momentum.id, "Volume vs average", "honeycomb", "US mega caps", json!({"metric": "volume_ratio"}), json!({"size": "m", "sort": "ticker"})),
        (
            momentum.id,
            "Trend filter",
            "honeycomb",
            "Crypto majors",
            json!({"metric": above_sma.unwrap_or_else(|| "change_pct".into())}),
            json!({"size": "s", "sort": "ticker"}),
        ),
    ];
    for (board_id, name, kind, hive_name, color_by, layout) in views {
        let Some((_, hive_id, _)) = hive(hive_name) else { continue };
        scan_store::create_view(
            pool,
            ViewInput { board_id, name, kind, hive_id: Some(*hive_id), color_by: &color_by, layout: &layout, sort: None },
        )
        .await?;
    }
    println!("scanner: {} items, {} hits", items.len(), hit_count);
    Ok(())
}

/// The bars up to and including `i`, so a verdict reads that bar as the newest closed one.
fn prefix(s: &Ohlcv, i: usize) -> Ohlcv {
    let n = i + 1;
    Ohlcv {
        ts: s.ts[..n].to_vec(),
        open: s.open[..n].to_vec(),
        high: s.high[..n].to_vec(),
        low: s.low[..n].to_vec(),
        close: s.close[..n].to_vec(),
        volume: s.volume[..n].to_vec(),
    }
}

// ── Options ──────────────────────────────────────────────────────────────────

/// The third Friday of the first month whose one is at least `days` away: a standard
/// monthly expiry.
fn monthly_expiry(today: Date, days: i64) -> Date {
    let floor = today + Duration::days(days);
    let (mut y, mut m) = (floor.year(), floor.month());
    loop {
        let first = Date::from_calendar_date(y, m, 1).expect("valid month start");
        let offset = (Weekday::Friday.number_days_from_monday() as i64 - first.weekday().number_days_from_monday() as i64)
            .rem_euclid(7);
        let third = first + Duration::days(offset + 14);
        if third >= floor {
            return third;
        }
        if m == Month::December {
            y += 1;
        }
        m = m.next();
    }
}

fn strike_step(spot: f64) -> f64 {
    if spot >= 100.0 { 5.0 } else if spot >= 25.0 { 1.0 } else { 0.5 }
}

/// The listed strike nearest `spot * factor`.
fn strike(spot: f64, factor: f64) -> f64 {
    let step = strike_step(spot);
    ((spot * factor) / step).round() * step
}

fn round2(v: f64) -> f64 {
    (v * 100.0).round() / 100.0
}

/// One leg of a saved strategy: (call?, strike factor, expiry DTE floor, signed contracts, iv).
type LegSpec = (bool, f64, i64, f64, f64);

/// (name, underlying, asset_type, stock shares, legs, notes)
const STRATEGIES: &[(&str, &str, &str, f64, &[LegSpec], &str)] = &[
    (
        "AAPL covered call",
        "AAPL",
        "equity",
        100.0,
        &[(true, 1.05, 40, -1.0, 0.24)],
        "Own 100 shares, sell the 5% out-of-the-money monthly against them. Roll at 21 days left.",
    ),
    (
        "AAPL cash-secured put",
        "AAPL",
        "equity",
        0.0,
        &[(false, 0.95, 30, -1.0, 0.27)],
        "Paid to wait for a lower entry. Cash for 100 shares set aside at the strike.",
    ),
    (
        "NVDA bull call spread",
        "NVDA",
        "equity",
        0.0,
        &[(true, 1.0, 35, 1.0, 0.46), (true, 1.10, 35, -1.0, 0.43)],
        "Defined-risk upside into the next earnings run-up.",
    ),
    (
        "SPY iron condor",
        "SPY",
        "etf",
        0.0,
        &[
            (false, 0.92, 45, 1.0, 0.22),
            (false, 0.95, 45, -1.0, 0.19),
            (true, 1.05, 45, -1.0, 0.14),
            (true, 1.08, 45, 1.0, 0.13),
        ],
        "Range view for the month. Close at half the credit or if a short strike is touched.",
    ),
    (
        "TSLA long straddle",
        "TSLA",
        "equity",
        0.0,
        &[(true, 1.0, 30, 1.0, 0.62), (false, 1.0, 30, 1.0, 0.63)],
        "Long volatility into the delivery numbers. Needs a move bigger than the debit.",
    ),
    (
        "QQQ collar",
        "QQQ",
        "etf",
        100.0,
        &[(false, 0.95, 60, 1.0, 0.21), (true, 1.05, 60, -1.0, 0.16)],
        "Protects a core holding: the call sold pays most of the put.",
    ),
    (
        "MSFT call calendar",
        "MSFT",
        "equity",
        0.0,
        &[(true, 1.0, 25, -1.0, 0.23), (true, 1.0, 85, 1.0, 0.25)],
        "Sells the front month's decay, keeps the back month's vega. Best if price pins the strike.",
    ),
];

/// The last stored close of an underlying, from whichever dataset holds it.
async fn last_close(pool: &PgPool, ticker: &str) -> Result<Option<f64>> {
    let row: Option<(f64,)> = sqlx::query_as(
        "SELECT b.close::float8 FROM histdata_bars b
         JOIN histdata_datasets d ON d.id = b.dataset_id
         WHERE d.provider = 'yahoo' AND d.ticker = $1
         ORDER BY b.ts DESC LIMIT 1",
    )
    .bind(ticker)
    .fetch_optional(pool)
    .await?;
    Ok(row.map(|r| r.0))
}

async fn options(pool: &PgPool) -> Result<()> {
    let today = OffsetDateTime::now_utc().date();
    let model = Model { style: Style::American, rate: 0.04, dividend: 0.0, dividends: &[] };
    let mut saved = 0;
    for (name, underlying, asset_type, shares, legs, notes) in STRATEGIES {
        let Some(spot) = last_close(pool, underlying).await? else {
            eprintln!("options strategy {name}: no stored close for {underlying}, left out");
            continue;
        };
        let mut out: Vec<Value> = Vec::new();
        if *shares != 0.0 {
            out.push(json!({ "kind": "stock", "strike": null, "expiry": null, "qty": shares, "price": round2(spot), "iv": null }));
        }
        for (call, factor, dte, qty, iv) in *legs {
            let k = strike(spot, *factor);
            let expiry = monthly_expiry(today, *dte);
            let premium = model
                .value(*call, spot, k, today, expiry, *iv)
                .with_context(|| format!("pricing {name}"))?;
            out.push(json!({
                "kind": if *call { "call" } else { "put" },
                "strike": k,
                "expiry": format!("{:04}-{:02}-{:02}", expiry.year(), expiry.month() as u8, expiry.day()),
                "qty": qty,
                "price": round2(premium.max(0.01)),
                "iv": iv,
            }));
        }
        sqlx::query(
            "INSERT INTO options_strategies (name, underlying, asset_type, provider, legs, notes)
             VALUES ($1, $2, $3, NULL, $4, $5)",
        )
        .bind(name)
        .bind(underlying)
        .bind(asset_type)
        .bind(Value::Array(out))
        .bind(notes)
        .execute(pool)
        .await?;
        saved += 1;
    }
    println!("options: {saved} strategies");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Over a scratch database (`OTW_TEST_DATABASE_URL`, skipped without it): the demo robots
    /// land on a paper account, disarmed and not ticking, their round trips at stored closes,
    /// one scaled x0.5 and one paused by its guard, each with its guard on the timeline.
    #[tokio::test]
    async fn the_demo_robots_are_one_scaled_and_one_paused() {
        let Ok(url) = std::env::var("OTW_TEST_DATABASE_URL") else { return };
        let pool = otw_store::connect_and_migrate(&url).await.unwrap();
        // A clean slate for this test's names.
        sqlx::query("DELETE FROM robots WHERE name LIKE '% (% by its guard)'").execute(&pool).await.unwrap();
        sqlx::query("DELETE FROM broker_accounts WHERE name = 'Demo paper account'").execute(&pool).await.unwrap();
        let mut closes: Vec<f64> = Vec::new();
        for (ticker, tf, step, base) in [("BTCUSDT", "1h", 60, 60_000.0), ("ETHUSDT", "15m", 15, 3_000.0)] {
            let ds = hist_store::upsert_dataset(&pool, "binance", "crypto", ticker, tf).await.unwrap();
            let start = OffsetDateTime::now_utc() - Duration::minutes(400 * step);
            let bars: Vec<Bar> = (0..400)
                .map(|i| {
                    let c = base + (i as f64 * 0.37).sin() * base * 0.015 + i as f64 * 3.0;
                    Bar { ts: start + Duration::minutes(i * step), open: c, high: c + 50.0, low: c - 50.0, close: c, volume: 1.0, adj_open: None, adj_high: None, adj_low: None, adj_close: None }
                })
                .collect();
            hist_store::write_bars(&pool, ds, &bars).await.unwrap();
            // The closes as stored, which is what the seed reads.
            closes.extend(hist_store::read_bars(&pool, ds, None, None, 5_000).await.unwrap().iter().map(|b| b.close));
        }
        for name in ["Trend pullback (daily)", "Range fade, both sides"] {
            sqlx::query("INSERT INTO backtest_strategies (id, name, description, tags, settings) SELECT $1, $2, '', '{}', '{\"mode\": \"long\"}' WHERE NOT EXISTS (SELECT 1 FROM backtest_strategies WHERE name = $2)")
                .bind(Uuid::new_v4())
                .bind(name)
                .execute(&pool)
                .await
                .unwrap();
        }
        robots(&pool).await.unwrap();

        let all = otw_store::robots::list_sessions(&pool).await.unwrap();
        let demo: Vec<_> = all.iter().filter(|s| s.name.ends_with("by its guard)")).collect();
        assert_eq!(demo.len(), 2);
        let now = OffsetDateTime::now_utc();
        for s in &demo {
            assert!(s.on_broker() && s.armed_at.is_none(), "{}: on the paper account, disarmed", s.name);
            assert!(s.next_run_at.is_none(), "{}: never ticks", s.name);
            let trades = otw_store::robots::list_trades(&pool, s.id, false).await.unwrap();
            assert!(trades.len() > 5 && trades.iter().all(|t| !t.open && t.robot_qty.is_some()), "{}: {} trades", s.name, trades.len());
            assert!(trades.iter().all(|t| t.trade["entry_price"].as_f64().is_some_and(|p| closes.contains(&p))), "{}: entries at stored closes", s.name);
            let g = crate::robots::guards::State::of(&s.guard_state);
            let events = otw_store::robots_guards::events(&pool, s.id, 10).await.unwrap();
            assert_eq!(events.len(), 1, "{}", s.name);
            if s.name.contains("paused") {
                assert!(g.holds(now).is_some_and(|h| h.contains("paused")), "{:?}", g.holds(now));
                assert_eq!(events[0].action["kind"], "pause");
            } else {
                assert_eq!(g.badge(now).as_deref(), Some("x0.5"));
                assert_eq!(events[0].action["kind"], "scale");
                assert!(trades.iter().any(|t| t.scale == rust_decimal::Decimal::new(5, 1)));
            }
        }
    }

    #[test]
    fn monthly_expiry_is_a_third_friday_past_the_floor() {
        let today = Date::from_calendar_date(2026, Month::November, 7).unwrap();
        let e = monthly_expiry(today, 30);
        assert_eq!(e, Date::from_calendar_date(2026, Month::December, 18).unwrap());
        assert_eq!(e.weekday(), Weekday::Friday);
        let near = monthly_expiry(today, 5);
        assert_eq!(near, Date::from_calendar_date(2026, Month::November, 20).unwrap());
        let wrap = monthly_expiry(Date::from_calendar_date(2026, Month::December, 20).unwrap(), 1);
        assert_eq!(wrap, Date::from_calendar_date(2027, Month::January, 15).unwrap());
    }

    #[test]
    fn strikes_land_on_listed_steps() {
        assert_eq!(strike(231.4, 1.05), 245.0);
        assert_eq!(strike(62.3, 0.95), 59.0);
        assert_eq!(strike(18.2, 1.0), 18.0);
    }

    #[test]
    fn seeded_signal_configs_parse_and_validate() {
        for (name, builder, config, _) in SIGNALS {
            let v: Value = serde_json::from_str(config).unwrap();
            let spec = eval::parse(builder, &v).unwrap_or_else(|e| panic!("{name}: {e}"));
            spec.validate().unwrap_or_else(|e| panic!("{name}: {e}"));
        }
    }

    #[test]
    fn alerts_name_seeded_signals_and_hives() {
        for (name, _, target, sigs, notify, _) in ALERTS {
            for s in *sigs {
                assert!(SIGNALS.iter().any(|(n, ..)| n == s), "{name}: unknown signal {s}");
            }
            assert!(["digest", "per_hit"].contains(notify));
            match target.strip_prefix("item:") {
                Some(t) => assert!(HIVES.iter().any(|(_, _, m)| m.iter().any(|i| i.2 == t)), "{name}: {t}"),
                None => assert!(HIVES.iter().any(|(h, ..)| h == target), "{name}: {target}"),
            }
        }
    }
}

// ── Trading Robots ───────────────────────────────────────────────────────────

/// One demo robot: its name, which saved strategy it froze, its policy, its guards, and how
/// its book ends (the guard state the last trades left).
struct DemoRobot {
    name: &'static str,
    ticker: &'static str,
    timeframe: &'static str,
    strategy: &'static str,
    capital: &'static str,
    guards: &'static str,
    /// Every n-th 1h bar opens a long held for `hold` bars.
    every: usize,
    hold: usize,
    qty: f64,
    /// The last `scaled` trades were taken at half size.
    scaled: usize,
    paused: bool,
}

const ROBOTS: &[DemoRobot] = &[
    DemoRobot {
        name: "BTC trend pullback (scaled by its guard)",
        ticker: "BTCUSDT",
        timeframe: "1h",
        strategy: "Trend pullback (daily)",
        capital: r#"{"allocation": "10000", "currency": "USDT", "percent_in": "40", "max_positions": 1}"#,
        guards: r#"[{"when": {"kind": "consecutive_losses", "n": 2}, "then": {"kind": "scale", "divisor": 2, "restore": {"kind": "after_trades", "n": 4}}},
                    {"when": {"kind": "drawdown_pct", "pct": 15, "from": "peak"}, "then": {"kind": "halt"}}]"#,
        every: 30,
        hold: 9,
        qty: 0.05,
        scaled: 2,
        paused: false,
    },
    DemoRobot {
        name: "ETH range fade (paused by its guard)",
        ticker: "ETHUSDT",
        timeframe: "15m",
        strategy: "Range fade, both sides",
        capital: r#"{"allocation": "5000", "currency": "USDT", "percent_in": "50", "max_orders_per_day": 6}"#,
        guards: r#"[{"when": {"kind": "consecutive_losses", "n": 3}, "then": {"kind": "pause", "days": 1}},
                    {"when": {"kind": "loss_pct", "pct": 3, "window": "day"}, "then": {"kind": "pause", "hours": 12}}]"#,
        every: 22,
        hold: 6,
        qty: 0.03,
        scaled: 0,
        paused: true,
    },
];

async fn robots(pool: &PgPool) -> Result<()> {
    use otw_store::robots as rstore;
    let modules = vec!["robots".to_string(), "trading".to_string()];
    let account = otw_store::brokers::create(pool, "paper", "Demo paper account", &modules, &json!({ "currency": "USDT", "start_balance": "100000" })).await?;
    crate::brokers::paper::open(pool, &account).await?;
    let rfc = |t: OffsetDateTime| t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default();
    let now = OffsetDateTime::now_utc();
    for r in ROBOTS {
        let Some(ds) = hist_store::find_dataset(pool, "binance", "crypto", r.ticker, r.timeframe).await? else {
            eprintln!("robot {}: no stored {} {} bars, left out", r.name, r.ticker, r.timeframe);
            continue;
        };
        let mut bars = hist_store::read_bars(pool, ds.id, None, None, 2_000).await?;
        bars.sort_by_key(|b| b.ts);
        if bars.len() < 200 {
            eprintln!("robot {}: {} bars, too few to walk a book", r.name, bars.len());
            continue;
        }
        let strategy: Option<(Uuid, Value)> = sqlx::query_as("SELECT id, settings FROM backtest_strategies WHERE name = $1")
            .bind(r.strategy)
            .fetch_optional(pool)
            .await?;
        let Some((strategy_id, settings)) = strategy else {
            eprintln!("robot {}: no saved strategy {}, left out", r.name, r.strategy);
            continue;
        };
        // Not ticking: a single occurrence in the past, so the demo never runs the engine.
        let input: rstore::SessionInput = serde_json::from_value(json!({
            "name": r.name, "strategy_id": strategy_id, "settings": settings, "dataset_ids": [ds.id],
            "window_bars": 2000, "feed": "hist", "kind": "once", "timezone": "UTC",
            "run_at": rfc(now - Duration::days(30)), "status": "active",
            "notify_when": "never", "cadence": "each",
            "capital": serde_json::from_str::<Value>(r.capital)?, "guards": serde_json::from_str::<Value>(r.guards)?,
            "strategy_name": r.strategy, "strategy_version": 0, "priority": if r.paused { 200 } else { 100 },
        }))?;
        let session = rstore::create_session(pool, &input, None, None).await?;
        let execution = json!({
            "target": "broker", "account_id": account.id, "account": account.name, "broker": "paper",
            "symbols": { format!("binance:{}", r.ticker): r.ticker }, "exits": "native", "max_position_qty": null,
        });
        otw_store::robots_exec::attach(pool, session.id, account.id, &execution).await?;
        let first = bars[0].ts;
        sqlx::query("UPDATE robots SET seeded_at = $2, inputs_hash = 'demo', created_at = $2 WHERE id = $1")
            .bind(session.id)
            .bind(first)
            .execute(pool)
            .await?;
        // The round trips, at the stored closes.
        let mut entries: Vec<usize> = (50..bars.len().saturating_sub(r.hold + 1)).step_by(r.every).collect();
        if r.paused {
            // End the book on the three losses that paused it.
            entries.truncate(entries.len().saturating_sub(1));
        }
        let mut losses_in_row = 0;
        let n = entries.len();
        for (k, i) in entries.into_iter().enumerate() {
            let (a, b) = (&bars[i], &bars[i + r.hold]);
            let mut exit_price = b.close;
            // The paused robot's last three trades are the losses its guard read.
            if r.paused && k + 3 >= n {
                exit_price = a.close.min(b.close) * 0.996;
            }
            let fees = (a.close + exit_price) * r.qty * 0.001;
            let pnl = (exit_price - a.close) * r.qty - fees;
            losses_in_row = if pnl < 0.0 { losses_in_row + 1 } else { 0 };
            let key = format!("{}|long|{}", r.ticker, rfc(a.ts));
            let trade = json!({
                "ticker": r.ticker, "direction": "long", "entry_ts": rfc(a.ts), "exit_ts": rfc(b.ts),
                "entry_price": a.close, "exit_price": exit_price, "qty": r.qty, "entries": 1,
                "exit_reason": if pnl < 0.0 { "stop_loss" } else { "signal" }, "pnl": pnl, "fees": fees,
                "return_pct": (exit_price / a.close - 1.0) * 100.0, "bars_held": r.hold, "mae": 0.0, "mfe": 0.0,
            });
            rstore::upsert_trade(pool, session.id, &key, r.ticker, "long", &rfc(a.ts), &rfc(b.ts), false, pnl, fees, &trade).await?;
            let scaled = r.scaled > 0 && k + r.scaled >= n;
            let scale = if scaled { rust_decimal::Decimal::new(5, 1) } else { rust_decimal::Decimal::ONE };
            let qty = otw_store::paper_broker::decimal_of(r.qty)? * scale;
            rstore::set_trade_size(pool, session.id, &key, qty, scale, "").await?;
            sqlx::query("UPDATE robot_trades SET opened_at = $3, closed_at = $4 WHERE session_id = $1 AND trade_key = $2")
                .bind(session.id)
                .bind(&key)
                .bind(a.ts)
                .bind(b.ts)
                .execute(pool)
                .await?;
        }
        let last = bars[bars.len() - 1].ts;
        let (state, action, trigger, message) = if r.paused {
            let until = now + Duration::hours(20);
            (
                json!({ "halt_kind": "pause", "halted_until": rfc(until), "halted_by": "pause 1 day(s) after 3 consecutive losses", "scale": "1" }),
                json!({ "kind": "pause", "until": rfc(until) }),
                json!({ "streak": losses_in_row.max(3) }),
                format!("Guard: pause 1 day(s) after 3 consecutive losses. No new entry until {}; exits are still managed.", rfc(until)),
            )
        } else {
            (
                json!({ "scale": "0.5", "scale_restore": { "kind": "after_trades", "n": 4 }, "scale_by": "divide the size by 2, restore after 4 trade(s) after 2 consecutive losses",
                        "triggered_at": rfc(last - Duration::hours(40)), "scale_trades": r.scaled }),
                json!({ "kind": "scale", "scale": "0.5", "divisor": 2, "restore": { "kind": "after_trades", "n": 4 } }),
                json!({ "streak": 2 }),
                "Guard: divide the size by 2, restore after 4 trade(s) after 2 consecutive losses. New entries are sized x0.5.".to_string(),
            )
        };
        rstore::set_guard_state(pool, session.id, &state).await?;
        let rules: Value = serde_json::from_str(r.guards)?;
        let rule = rules[0].clone();
        otw_store::robots_guards::add_event(pool, session.id, now - Duration::hours(4), &rule, &action, &trigger).await?;
        rstore::add_event(pool, session.id, "guard", &json!({ "guard": action }), &format!("{}: guard", r.name), &message, false).await?;
        println!("robot {}: {n} round trips", r.name);
    }
    Ok(())
}

// ── Lab ──────────────────────────────────────────────────────────────────────

/// The example studies, by title: their presence makes the Lab seed a no-op.
pub(crate) const LAB_STUDIES: &[&str] = &[
    "Crypto volatility and regimes",
    "Apple daily: risk and sizing",
    "US large caps: what diversifies what",
    "Buying hourly dips in crypto",
];

/// The daily stocks and index funds of the third study, and the hourly pairs of the fourth:
/// series the scanner seed already downloaded, the first one the study's reference.
const LAB_LARGE_CAPS: &[&str] = &["SPY", "AAPL", "MSFT", "AMZN", "GOOGL", "META", "TSLA"];
const LAB_HOURLY_PAIRS: &[&str] = &["BTCUSDT", "SOLUSDT", "XRPUSDT", "BNBUSDT", "DOGEUSDT"];

/// A state over `pool` for the seed: the Lab is seeded through its own routes, which take
/// one. No secret is sealed with this cipher (the Lab stores none); piece bytes go to the
/// upload dir the server reads, `OTW_UPLOAD_DIR` as in `main`.
async fn lab_state(pool: &PgPool) -> Result<crate::AppState> {
    let cipher = otw_store::crypto::SecretCipher::from_master("demo-seed-lab")?;
    let http = reqwest::Client::new();
    let live = crate::live::hub::LiveHub::new(pool.clone(), http.clone(), cipher.clone());
    let upload_dir = std::path::PathBuf::from(std::env::var("OTW_UPLOAD_DIR").unwrap_or_else(|_| "/data/uploads".to_string()));
    Ok(crate::AppState {
        pool: pool.clone(),
        upload_dir,
        cipher: cipher.clone(),
        scheduler: otw_scheduler::Scheduler::new(pool.clone(), cipher.clone()),
        findb_importing: Default::default(),
        mportfolios_refresh: crate::mportfolios_job::new_lock(),
        watchlists_refresh: crate::watchlists::new_lock(),
        http: http.clone(),
        live: live.clone(),
        live_alerts: crate::histviz_live_alerts::spawn(pool.clone(), live, crate::histviz_alerts::AlertCx { cipher, http }),
        exchanges: crate::exchanges::load(pool).await,
        submit_limiter: crate::community_docs_api::SubmitLimiter::new(),
        optimizer: std::sync::Arc::new(crate::backtest::optimize::Jobs::new()),
        notifications: crate::notifications_stream::NotifHub::new(),
    })
}

/// The routes the Lab seed drives, and the ones those reach in turn (a run calls its Quant
/// endpoint, a table's columns and rows are the Editor's).
fn lab_router() -> axum::Router<crate::AppState> {
    axum::Router::new()
        .merge(crate::documents::routes())
        .merge(crate::databases::routes())
        .merge(crate::quant_api::routes())
        .merge(crate::lab_api::routes())
        .merge(crate::lab_links_api::routes())
        .merge(crate::lab_pieces_api::routes())
        .merge(crate::lab_report_api::routes())
}

async fn lab(pool: &PgPool) -> Result<()> {
    let state = lab_state(pool).await?;
    crate::internal_call::init(lab_router().with_state(state.clone()));
    lab_seed(&state).await
}

/// One call through the real router; an answer that is not a success is an error.
async fn lab_api(state: &crate::AppState, as_run: Option<(Uuid, &'static str)>, method: &str, path: &str, body: Option<Value>) -> Result<Value> {
    let (status, text) = match as_run {
        Some((run_id, actor)) => {
            crate::internal_call::call_as(state, method, path, body, crate::internal_call::LabCaller { actor, run_id }).await?
        }
        None => crate::internal_call::call(state, method, path, body).await?,
    };
    if !status.is_success() {
        anyhow::bail!("{method} {path}: {status} {text}");
    }
    Ok(serde_json::from_str(&text).unwrap_or(Value::Null))
}

fn lab_id(v: &Value) -> Result<Uuid> {
    v["id"].as_str().and_then(|s| s.parse().ok()).context("an id in the answer")
}

/// Run one catalog action; a run that ends in error is removed again (the demo shows what
/// the data answers, not a refusal), so `None` then.
async fn lab_run(
    state: &crate::AppState,
    study: Uuid,
    as_run: Option<(Uuid, &'static str)>,
    action: &str,
    datasets: &[Uuid],
    params: Value,
) -> Result<Option<Value>> {
    let body = json!({ "action_id": action, "dataset_ids": datasets, "params": params });
    let run = lab_api(state, as_run, "POST", &format!("/api/lab/studies/{study}/runs"), Some(body)).await?;
    if run["status"] != "done" {
        eprintln!("lab demo: {action} ended {} ({}), left out", run["status"], run["error"]);
        otw_store::lab::delete_run(&state.pool, lab_id(&run)?).await?;
        return Ok(None);
    }
    Ok(Some(run))
}

/// The first `n` scalar figures of a stored result, as numbers read from it.
fn lab_figures(result: &Value, n: usize) -> Vec<(String, f64)> {
    crate::lab::report::scalar_metrics(result)
        .into_iter()
        .filter_map(|(path, _)| {
            let pointer = format!("/{}", path.replace('.', "/"));
            result.pointer(&pointer).and_then(Value::as_f64).map(|v| (path, v))
        })
        .take(n)
        .collect()
}

/// A stored event of an agent run tree.
async fn lab_event(pool: &PgPool, root: Uuid, run: Uuid, kind: &str, data: Value) -> Result<()> {
    otw_store::lab_agent::insert_event(pool, root, run, kind, &data).await?;
    Ok(())
}

/// A tool call as the run's feed stores it, its result the answer cut like the loop cuts it.
async fn lab_tool(pool: &PgPool, root: Uuid, run: Uuid, n: usize, name: &str, input: Value, result: &Value) -> Result<()> {
    let text = crate::agent::truncate(&result.to_string(), 1500);
    let data = json!({ "run_id": run, "tool_use_id": format!("demo-{run}-{n}"), "name": name, "input": input, "result": text, "is_error": false });
    lab_event(pool, root, run, "tool", data).await
}

/// A finished turn of a run: what it said, how many tools it called. No provider ran, so no
/// usage is claimed.
async fn lab_turn(pool: &PgPool, root: Uuid, run: Uuid, turn: i32, text: &str, tool_calls: i32) -> Result<()> {
    let usage = otw_store::lab_agent::Usage::default();
    let data = json!({ "run_id": run, "turn": turn, "text": text, "thinking_chars": 0, "tool_calls": tool_calls, "usage": usage });
    lab_event(pool, root, run, "turn", data).await
}

/// An agent run row (main, or a sub-agent under `parent`) with its conversation.
async fn lab_agent_run(pool: &PgPool, study: Uuid, goal: &str, parent: Option<Uuid>) -> Result<Uuid> {
    let persona = otw_store::agent::default_agent(pool).await?.id;
    let conv = otw_store::agent::create_lab_conversation(pool, persona, None, &format!("Lab demo: {goal}")).await?;
    let id = otw_store::lab_agent::create_agent_run(
        pool,
        &otw_store::lab_agent::NewAgentRun {
            study_id: study,
            actor: if parent.is_some() { "subagent" } else { "agent" },
            role: if parent.is_some() { "subagent" } else { "main" },
            goal,
            conversation_id: conv.id,
            settings: &json!({}),
            parent_run_id: parent,
            root_run_id: parent,
        },
    )
    .await?;
    Ok(id)
}

/// A table with typed columns and rows, made through the Lab and Editor routes.
async fn lab_table(
    state: &crate::AppState,
    study: Uuid,
    as_run: Option<(Uuid, &'static str)>,
    title: &str,
    columns: &[(&str, &str)],
    rows: &[Vec<Value>],
) -> Result<Uuid> {
    let t = lab_api(state, as_run, "POST", &format!("/api/lab/studies/{study}/tables"), Some(json!({ "title": title }))).await?;
    let table = lab_id(&t)?;
    let mut ids = Vec::new();
    for (name, kind) in columns {
        let c = lab_api(state, None, "POST", &format!("/api/databases/{table}/columns"), Some(json!({ "name": name, "type": kind }))).await?;
        ids.push(c["column"]["id"].as_str().context("a column id")?.to_string());
    }
    for row in rows {
        let cells: Map<String, Value> = ids.iter().cloned().zip(row.iter().cloned()).collect();
        lab_api(state, None, "POST", &format!("/api/databases/{table}/rows"), Some(json!({ "cells": cells }))).await?;
    }
    Ok(table)
}

/// Rows `(run label, metric, value)` and the same as csv text.
fn lab_rows(runs: &[(&str, &Value)], per_run: usize) -> (Vec<Vec<Value>>, String) {
    let mut rows = Vec::new();
    let mut csv = String::from("run,metric,value\n");
    for (label, run) in runs {
        for (metric, v) in lab_figures(&run["result"], per_run) {
            csv.push_str(&format!("{label},{metric},{v}\n"));
            rows.push(vec![json!(label), json!(metric), json!(v)]);
        }
    }
    (rows, csv)
}

/// The demo's Lab: four studies over the stored datasets, their runs computed now by the
/// Quant endpoints the actions name, tables and pieces filled from those results, links, a
/// finished agent run with one sub-agent and their feed, and reports. Idempotent.
pub(crate) async fn lab_seed(state: &crate::AppState) -> Result<()> {
    let pool = &state.pool;
    let present: bool = sqlx::query_scalar("SELECT EXISTS (SELECT 1 FROM lab_studies WHERE title = ANY($1))")
        .bind(LAB_STUDIES)
        .fetch_one(pool)
        .await?;
    if present {
        println!("lab: demo studies already present");
        return Ok(());
    }
    let find = |p: &'static str, a: &'static str, t: &'static str, tf: &'static str| async move {
        hist_store::find_dataset(pool, p, a, t, tf).await.map(|d| d.map(|d| d.id))
    };
    let btc = find("binance", "crypto", "BTCUSDT", "1h").await?;
    let eth = find("binance", "crypto", "ETHUSDT", "15m").await?;
    let aapl = find("yahoo", "equity", "AAPL", "1d").await?;
    let msft = find("yahoo", "equity", "MSFT", "1d").await?;
    let folder = lab_api(state, None, "POST", "/api/lab/folders", Some(json!({ "name": "Examples" }))).await?;
    let folder = lab_id(&folder)?;
    let mut made = 0;
    match btc {
        Some(btc) => {
            lab_crypto(state, folder, btc, eth).await?;
            made += 1;
        }
        None => eprintln!("lab demo: no BTCUSDT 1h bars, the crypto study is left out"),
    }
    match aapl {
        Some(aapl) => {
            lab_equity(state, folder, aapl, msft).await?;
            made += 1;
        }
        None => eprintln!("lab demo: no AAPL 1d bars, the equity study is left out"),
    }
    let mut caps = Vec::new();
    for t in LAB_LARGE_CAPS {
        caps.extend(hist_store::find_dataset(pool, "yahoo", "equity", t, "1d").await?);
    }
    let mut pairs = Vec::new();
    for t in LAB_HOURLY_PAIRS {
        pairs.extend(hist_store::find_dataset(pool, "binance", "crypto", t, "1h").await?);
    }
    if caps.len() >= 3 {
        lab_diversify(state, folder, &caps).await?;
        made += 1;
    } else {
        eprintln!("lab demo: fewer than 3 daily stocks, the diversification study is left out");
    }
    if pairs.len() >= 2 {
        lab_dips(state, folder, &pairs).await?;
        made += 1;
    } else {
        eprintln!("lab demo: fewer than 2 hourly pairs, the dip study is left out");
    }
    println!("lab: {made} demo studies");
    Ok(())
}

/// A universe of a study: its name, what it is for, its datasets and, when it has one, its
/// window.
struct LabUniverse<'a> {
    name: &'a str,
    description: &'a str,
    datasets: &'a [Uuid],
    window: Option<(Date, Date)>,
}

async fn lab_study(state: &crate::AppState, folder: Uuid, title: &str, question: &str, context: &str, tags: &[&str], universe: LabUniverse<'_>) -> Result<Value> {
    let mut body = json!({ "name": universe.name, "description": universe.description, "dataset_ids": universe.datasets });
    if let Some((from, until)) = universe.window {
        body["date_from"] = json!(from.to_string());
        body["date_until"] = json!(until.to_string());
    }
    let u = lab_api(state, None, "POST", "/api/lab/universes", Some(body)).await?;
    let s = lab_api(
        state,
        None,
        "POST",
        "/api/lab/studies",
        Some(json!({ "title": title, "question": question, "context": context, "folder_id": folder, "tags": tags })),
    )
    .await?;
    lab_api(state, None, "PATCH", &format!("/api/lab/studies/{}", lab_id(&s)?), Some(json!({ "universe_ids": [lab_id(&u)?] }))).await
}

/// The days every one of `sets` holds: a closed window, so the universe stays ready however
/// old the demo's bars get.
fn lab_window(sets: &[hist_store::Dataset]) -> Option<(Date, Date)> {
    let from = sets.iter().filter_map(|d| d.range_from).max()?.date().next_day()?;
    let until = sets.iter().filter_map(|d| d.range_to).min()?.date();
    (from < until).then_some((from, until))
}

/// One action on every asset of `datasets`, as a batch: its group and its comparison. An
/// asset the data cannot answer leaves an error run, removed: the demo shows what it answers.
async fn lab_batch(state: &crate::AppState, study: Uuid, action: &str, datasets: &[Uuid], params: Value) -> Result<(Uuid, Value)> {
    let body = json!({ "action_id": action, "dataset_ids": datasets, "params": params });
    let b = lab_api(state, None, "POST", &format!("/api/lab/studies/{study}/runs/batch"), Some(body)).await?;
    let group = b["group_id"].as_str().and_then(|g| g.parse().ok()).context("the batch's group")?;
    for r in b["runs"].as_array().into_iter().flatten().filter(|r| r["status"] != "done") {
        eprintln!("lab demo: batch {action} ended {} ({}), left out", r["status"], r["error"]);
        otw_store::lab::delete_run(&state.pool, lab_id(r)?).await?;
    }
    Ok((group, b["comparison"].clone()))
}

/// A demo report under construction. Its prose says what was asked and how to read it; every
/// figure, verdict and chart is read from a stored run, so the text holds whatever the bars say.
struct LabReport(String);

impl LabReport {
    fn new(title: &str, question: &str, method: &str) -> Self {
        Self(format!("# {title}\n\n## Question\n\n{question}\n\n## Method\n\n{method}\n\n"))
    }

    fn text(&mut self, text: &str) {
        self.0.push_str(&format!("{text}\n\n"));
    }

    fn chart(&mut self, spec: Value) {
        self.0.push_str(&format!("```chart\n{spec}\n```\n\n"));
    }

    /// A section on one run: how to read it, its verdict, its key figures, its charts. Left
    /// out with the run.
    fn run(&mut self, title: &str, reading: &str, run: &Option<Value>, charts: &[(&str, &str)]) {
        let Some(run) = run else { return };
        let id = run["id"].as_str().unwrap_or_default();
        self.text(&format!("## {title}"));
        self.text(reading);
        if let Some(v) = run["result"].pointer("/verdict/sentence").and_then(Value::as_str) {
            self.text(&format!("**Verdict.** {v} [run:{id}]"));
        }
        let lines = run["action_id"].as_str().and_then(crate::lab::actions::find).map(|a| crate::lab::report::figures(a, &run["result"])).unwrap_or_default();
        if !lines.is_empty() {
            self.text(&lines.join("\n"));
            self.text(&format!("Source: [run:{id}]"));
        }
        for (chart, title) in charts {
            self.chart(json!({ "run": id, "chart": chart, "title": title }));
        }
    }

    /// A batch as charts, one bar per asset for each of its figures.
    fn group(&mut self, title: &str, reading: &str, group: Uuid, figures: &[(&str, &str)]) {
        self.text(&format!("## {title}"));
        self.text(&format!("{reading} [group:{group}]"));
        for (figure, title) in figures {
            self.chart(json!({ "group": group, "y": figure, "title": title }));
        }
    }

    /// Store it, and say which chart the page could not draw.
    async fn save(self, state: &crate::AppState, study: Uuid) -> Result<Value> {
        let base = format!("/api/lab/studies/{study}/report");
        let saved = lab_api(state, None, "PUT", &base, Some(json!({ "markdown": self.0 }))).await?;
        for f in lab_api(state, None, "GET", &format!("{base}/figures"), None).await?.as_array().into_iter().flatten() {
            if let Some(e) = f["error"].as_str() {
                eprintln!("lab demo: a report chart is not drawn: {e}");
            }
        }
        Ok(saved)
    }
}

/// The asset whose stored figure is the lowest and the one whose is the highest.
fn lab_extremes<'a>(rows: &'a [(String, f64)]) -> Option<(&'a (String, f64), &'a (String, f64))> {
    let low = rows.iter().min_by(|a, b| a.1.total_cmp(&b.1))?;
    let high = rows.iter().max_by(|a, b| a.1.total_cmp(&b.1))?;
    Some((low, high))
}

/// `(ticker, figure)` of each asset of a batch's comparison that has the figure.
fn lab_by_asset(comparison: &Value, figure: &str) -> Vec<(String, f64)> {
    let rows = comparison["rows"].as_array().into_iter().flatten();
    rows.filter_map(|r| Some((r["label"].as_str()?.split(' ').next()?.to_string(), r["values"][figure].as_f64()?))).collect()
}

/// The asset's profile, and the risk of every asset of the universe as one batch with its
/// comparison. Made first, so the study's own single run stays the newest of its action.
async fn lab_discover(state: &crate::AppState, study: Uuid, asset: Uuid, universe: &[Uuid]) -> Result<(Option<Uuid>, Option<Value>)> {
    let mut group = None;
    if universe.len() > 1 {
        group = Some(lab_batch(state, study, "single", universe, json!({})).await?.0);
    }
    Ok((group, lab_run(state, study, None, "profile", &[asset], json!({})).await?))
}

/// Crypto: two runs by the user, then the agent's run, its sub-agent, the table, the pieces
/// and the report it wrote.
async fn lab_crypto(state: &crate::AppState, folder: Uuid, btc: Uuid, eth: Option<Uuid>) -> Result<()> {
    let pool = &state.pool;
    let majors: Vec<Uuid> = std::iter::once(btc).chain(eth).collect();
    let s = lab_study(
        state,
        folder,
        LAB_STUDIES[0],
        "Does Bitcoin's hourly volatility cluster into regimes, and does Ether's 15 minute return distribution look the same?",
        "Example study seeded with the demo. Every figure comes from the stored bars, computed by the Quant tools when the demo was built.",
        &["demo", "crypto", "volatility"],
        LabUniverse {
            name: "Crypto majors",
            description: "Bitcoin by the hour and Ether by the quarter hour.",
            datasets: &majors,
            window: None,
        },
    )
    .await?;
    let study = lab_id(&s)?;
    let base = format!("/api/lab/studies/{study}");
    let (group, profile) = lab_discover(state, study, btc, &majors).await?;
    let single = lab_run(state, study, None, "single", &[btc], json!({})).await?;
    let vol = lab_run(state, study, None, "volatility", &[btc], json!({})).await?;

    // The agent.
    let goal = "Describe BTCUSDT 1h volatility regimes and compare with the ETH 15m return distribution.";
    let main = lab_agent_run(pool, study, goal, None).await?;
    let agent = Some((main, "agent"));
    lab_event(pool, main, main, "status", json!({ "status": "running", "waiting": false })).await?;
    lab_turn(pool, main, main, 1, "I start from the user's two runs, fit volatility regimes on BTCUSDT 1h, and hand the ETH distribution to a sub-agent.", 2).await?;
    let regimes = lab_run(state, study, agent, "regimes", &[btc], json!({ "states": 2 })).await?;
    if let Some(r) = &regimes {
        lab_tool(pool, main, main, 1, "lab_run_action", json!({ "action_id": "regimes", "dataset_ids": [btc], "params": { "states": 2 } }), r).await?;
        lab_event(pool, main, main, "action_run", json!({ "run_id": main, "action_run_id": r["id"], "action_id": "regimes", "status": "done" })).await?;
    }

    // The sub-agent.
    let task_title = "ETH 15m return distribution";
    let sub = lab_agent_run(pool, study, &format!("{task_title}: run the distribution statistics and summarize them."), Some(main)).await?;
    sqlx::query("UPDATE lab_agent_runs SET task = $2, spawn_tool_use_id = $3 WHERE run_id = $1")
        .bind(sub)
        .bind(json!({ "title": task_title, "instructions": "Run the distribution statistics on the ETH dataset of the universe and summarize them." }))
        .bind(format!("demo-{main}-2"))
        .execute(pool)
        .await?;
    lab_tool(pool, main, main, 2, "lab_spawn_subagents", json!({ "tasks": [{ "title": task_title }] }), &json!({ "spawned": [sub] })).await?;
    lab_event(pool, main, main, "subagent", json!({ "run_id": sub, "title": task_title, "status": "running", "summary": null })).await?;
    lab_event(pool, main, sub, "status", json!({ "status": "running", "waiting": false })).await?;
    lab_turn(pool, main, sub, 1, "Running the distribution statistics on the ETH dataset.", 1).await?;
    let target = eth.unwrap_or(btc);
    let stats = lab_run(state, study, Some((sub, "subagent")), "stats", &[target], json!({})).await?;
    if let Some(r) = &stats {
        lab_tool(pool, main, sub, 1, "lab_run_action", json!({ "action_id": "stats", "dataset_ids": [target] }), r).await?;
        lab_event(pool, main, sub, "action_run", json!({ "run_id": sub, "action_run_id": r["id"], "action_id": "stats", "status": "done" })).await?;
    }
    let sub_summary = "Distribution statistics stored as a run of the study; the figures are in its result and in the key figures table.";
    lab_turn(pool, main, sub, 2, sub_summary, 1).await?;
    lab_tool(pool, main, sub, 2, "lab_return", json!({ "summary": sub_summary }), &json!({ "ok": true })).await?;
    otw_store::lab_agent::set_rounds(pool, sub, 2).await?;
    otw_store::lab_agent::set_status(pool, sub, "done", None, Some(&json!({ "summary": sub_summary }))).await?;
    lab_event(pool, main, main, "subagent", json!({ "run_id": sub, "title": task_title, "status": "done", "summary": sub_summary })).await?;

    // The table and the pieces, filled from the stored results.
    let stats_label = if eth.is_some() { "stats ETHUSDT 15m" } else { "stats BTCUSDT 1h" };
    let mut sources: Vec<(&str, &Value)> = Vec::new();
    for (label, r) in [("single BTCUSDT 1h", &single), ("volatility BTCUSDT 1h", &vol), ("regimes BTCUSDT 1h", &regimes), (stats_label, &stats)] {
        if let Some(r) = r {
            sources.push((label, r));
        }
    }
    let (rows, csv) = lab_rows(&sources, 6);
    let columns = [("Run", "text"), ("Metric", "text"), ("Value", "number")];
    let table = lab_table(state, study, agent, "Key figures", &columns, &rows).await?;
    lab_tool(pool, main, main, 3, "lab_table_create", json!({ "title": "Key figures", "columns": columns.iter().map(|(n, t)| json!({ "name": n, "type": t })).collect::<Vec<_>>() }), &json!({ "table_id": table })).await?;
    lab_event(pool, main, main, "table", json!({ "run_id": main, "table_id": table, "title": "Key figures", "rows_added": 0 })).await?;
    lab_tool(pool, main, main, 4, "lab_table_append", json!({ "table_id": table, "rows": rows.len() }), &json!({ "appended": rows.len() })).await?;
    lab_event(pool, main, main, "table", json!({ "run_id": main, "table_id": table, "title": "Key figures", "rows_added": rows.len() })).await?;
    let csv_piece = lab_api(state, agent, "POST", &format!("{base}/pieces/text"), Some(json!({ "name": "key-figures.csv", "content": csv }))).await?;
    lab_tool(pool, main, main, 5, "lab_piece_save", json!({ "name": "key-figures.csv" }), &json!({ "piece_id": csv_piece["id"] })).await?;
    lab_event(pool, main, main, "piece", json!({ "run_id": main, "piece_id": csv_piece["id"], "name": csv_piece["name"], "mime": csv_piece["mime"], "size": csv_piece["size"], "kind": csv_piece["kind"] })).await?;
    let method = "# Method\n\n- Distribution and tail risk: the `single` action on BTCUSDT 1h.\n- Range based volatility and its cone: the `volatility` action.\n- Two state Gaussian regimes of the hourly returns: the `regimes` action.\n- The ETH side: the `stats` action, run by a sub-agent.\n\nEach figure in the report cites the run it was read from.\n";
    let note = lab_api(state, agent, "POST", &format!("{base}/pieces/text"), Some(json!({ "name": "method-notes.md", "content": method }))).await?;
    lab_tool(pool, main, main, 6, "lab_piece_save", json!({ "name": "method-notes.md" }), &json!({ "piece_id": note["id"] })).await?;
    lab_event(pool, main, main, "piece", json!({ "run_id": main, "piece_id": note["id"], "name": note["name"], "mime": note["mime"], "size": note["size"], "kind": note["kind"] })).await?;
    lab_tool(pool, main, main, 7, "lab_piece_read", json!({ "piece_id": csv_piece["id"] }), &json!(csv.lines().take(4).collect::<Vec<_>>().join("\n"))).await?;

    // Links: the dataset it read, consulted.
    let link = lab_api(state, agent, "POST", &format!("{base}/links"), Some(json!({ "module": "histdata", "kind": "dataset", "object_id": btc }))).await?;
    lab_event(pool, main, main, "link", json!({ "run_id": main, "link_id": link["id"], "module": "histdata", "kind": "dataset", "object_id": btc, "label": link["label"], "temporary": false })).await?;

    // Notes and the report.
    let study_row = otw_store::lab::get_study(pool, study).await?.context("the study")?;
    let notes_doc = crate::lab::agent::notes_page(state, &study_row, goal).await.map_err(|e| anyhow::anyhow!("the notes page: {}", e.message()))?;
    let doc = otw_store::documents::get(pool, notes_doc).await?.and_then(|d| d.content).unwrap_or(json!({ "type": "doc" }));
    let doc = crate::lab::agent::notes::write_section(&doc, "Plan", "- Distribution and volatility of BTCUSDT 1h\n- Two state regimes\n- ETH 15m distribution (sub-agent)\n- Key figures table, report", false);
    let doc = crate::lab::agent::notes::write_section(&doc, "Progress", "All runs done; key figures table filled from their results.", false);
    otw_store::documents::update(pool, notes_doc, None, Some(&doc), None).await?;
    lab_event(pool, main, main, "notes", json!({ "run_id": main, "section": "plan", "mode": "replace" })).await?;
    let mut md = LabReport::new(
        LAB_STUDIES[0],
        "Does Bitcoin's hourly volatility cluster into regimes, and does Ether's 15 minute return distribution look the same?",
        &format!(
            "Written by the study agent from the stored runs: risk and range volatility of BTCUSDT 1h, two Gaussian regimes of its hourly returns, and the distribution of ETHUSDT 15m, which a sub-agent ran. The figures are collected in [table:{table}] and the method is in [piece:{}].",
            note["id"].as_str().unwrap_or_default()
        ),
    );
    md.run("Bitcoin at a glance", "The profile covers the whole stored history. The drawdown shows how deep and how long the falls were.", &profile, &[("price", "BTCUSDT 1h, price"), ("rolling_vol", "BTCUSDT 1h, rolling volatility")]);
    md.run("Tail risk", "Losses are per hourly bar. An expected shortfall well past the value at risk means a fat tail.", &single, &[("drawdown", "BTCUSDT 1h, drawdown")]);
    md.run("Volatility", "Range based estimators use the high and low of each bar, so they see moves the closes hide.", &vol, &[]);
    md.run("Regimes", "Two states are fitted on the returns: a calm one and an agitated one. The longer a state lasts once entered, the more volatility clusters.", &regimes, &[]);
    md.run("Ether, 15 minute returns", "The same question on a faster clock. An excess kurtosis above 0 means more extreme bars than a normal distribution gives.", &stats, &[("variance_ratio", "ETHUSDT 15m, variance ratio by lag")]);
    if let Some(g) = group {
        md.group("Side by side", "Annual volatility and worst fall of each asset, each over its own history.", g, &[("volatility", "Annual volatility"), ("max_drawdown", "Max drawdown")]);
    }
    md.text("## Limits\n\nThe two series do not share a clock, so their per bar figures are not comparable one to one. Regimes are fitted on the whole history and describe the past: they are not a forecast.");
    let report = md.0.clone();
    let built = md.save(state, study).await?;
    lab_tool(pool, main, main, 8, "lab_report_write", json!({ "markdown": crate::agent::truncate(&report, 200) }), &json!({ "ok": true, "report_doc_id": built["doc_id"] })).await?;
    lab_event(pool, main, main, "notes", json!({ "run_id": main, "section": "report", "mode": "replace" })).await?;
    let final_text = "Done: regimes fitted, the ETH distribution summarized by the sub-agent, the key figures table and the report written with a citation next to every figure.";
    lab_turn(pool, main, main, 2, final_text, 0).await?;
    otw_store::lab_agent::set_rounds(pool, main, 9).await?;
    otw_store::lab_agent::set_status(pool, main, "done", None, Some(&json!({ "summary": final_text, "report_doc_id": built["doc_id"] }))).await?;
    lab_event(pool, main, main, "status", json!({ "status": "done", "reason": null, "waiting": false })).await?;
    Ok(())
}

/// Equities: the user's own runs (an event study with its verdict and a condition backtest
/// among them), a table, two pieces, a link and the default report.
async fn lab_equity(state: &crate::AppState, folder: Uuid, aapl: Uuid, msft: Option<Uuid>) -> Result<()> {
    let assets: Vec<Uuid> = std::iter::once(aapl).chain(msft).collect();
    let s = lab_study(
        state,
        folder,
        LAB_STUDIES[1],
        "How risky is Apple on daily bars, and how does it move with Microsoft?",
        "Example study seeded with the demo, run by hand from the Lab page. No agent.",
        &["demo", "equities", "risk"],
        LabUniverse { name: "US tech", description: "Apple and Microsoft on daily bars.", datasets: &assets, window: None },
    )
    .await?;
    let study = lab_id(&s)?;
    let base = format!("/api/lab/studies/{study}");
    let (group, profile) = lab_discover(state, study, aapl, &assets).await?;
    let single = lab_run(state, study, None, "single", &[aapl], json!({ "confidence": 95 })).await?;
    let stats = lab_run(state, study, None, "stats", &[aapl], json!({})).await?;
    let vol = lab_run(state, study, None, "volatility", &[aapl], json!({})).await?;
    let pair = match msft {
        Some(msft) => lab_run(state, study, None, "pairs", &[msft, aapl], json!({ "measure": "1d" })).await?,
        None => None,
    };
    // An idea tested two ways: what followed a 2 % down day (an event study with its verdict),
    // and the rule "buy after it, hold 5 days" backtested in the Lab against buy and hold.
    let events = lab_run(state, study, None, "events", &[aapl], json!({ "condition.kind": "big_down", "condition.pct": 2, "horizons": [1, 5, 10, 20], "key_horizon": 5 })).await?;
    let rule = json!({ "source": "condition_hold", "direction": "long", "condition": "big_down", "pct": 2, "hold": 5 });
    let sizing = lab_run(state, study, None, "voltarget", &[aapl], json!({ "target": 15 })).await?;
    let backtest = lab_run(state, study, None, "backtest", &[aapl], json!({ "strategy": rule })).await?;
    let mut sources: Vec<(&str, &Value)> = Vec::new();
    for (label, r) in [("single AAPL 1d", &single), ("stats AAPL 1d", &stats), ("volatility AAPL 1d", &vol)] {
        if let Some(r) = r {
            sources.push((label, r));
        }
    }
    let (rows, csv) = lab_rows(&sources, 5);
    let table = lab_table(state, study, None, "Risk snapshot", &[("Run", "text"), ("Metric", "text"), ("Value", "number")], &rows).await?;
    lab_api(state, None, "POST", &format!("{base}/pieces/text"), Some(json!({ "name": "risk-snapshot.csv", "content": csv }))).await?;
    let reading = "# Reading list\n\n- Volatility cones: how far today's realized volatility sits in its own history.\n- Cornish-Fisher VaR: the normal quantile corrected for skew and kurtosis.\n- Engle-Granger: a spread that keeps coming back is cointegration, not correlation.\n";
    let reading = lab_api(state, None, "POST", &format!("{base}/pieces/text"), Some(json!({ "name": "reading-list.md", "content": reading }))).await?;
    lab_api(state, None, "POST", &format!("{base}/links"), Some(json!({ "module": "histdata", "kind": "dataset", "object_id": aapl }))).await?;
    let mut md = LabReport::new(
        LAB_STUDIES[1],
        "How risky is Apple on daily bars, and how does it move with Microsoft?",
        &format!("Risk, distribution and volatility of AAPL 1d, its pair with Microsoft, a position sized on volatility, then one idea tested two ways: buying after a day down 2 % or more. The figures are in [table:{table}], the terms in [piece:{}].", reading["id"].as_str().unwrap_or_default()),
    );
    md.run("Apple at a glance", "The profile covers the whole stored history.", &profile, &[("price", "AAPL 1d, price"), ("monthly_return", "AAPL 1d, mean monthly return by month")]);
    md.run("Daily risk", "The value at risk is the loss one day in twenty exceeds. The expected shortfall is the mean loss on those days.", &single, &[("drawdown", "AAPL 1d, drawdown")]);
    md.run("Distribution", "How far the daily returns are from a normal law, and whether one day says something of the next.", &stats, &[("variance_ratio", "AAPL 1d, variance ratio by lag")]);
    md.run("Volatility", "Range based estimators next to the plain one.", &vol, &[]);
    md.run("With Microsoft", "Two stocks can rise together without any spread that comes back: correlation and cointegration are two questions.", &pair, &[("rolling_corr", "MSFT and AAPL, rolling correlation"), ("spread_z", "MSFT and AAPL, spread z-score")]);
    md.run("Sizing", "The position is scaled each day so that its volatility aims at 15 % a year: smaller when the stock is agitated, larger when it is calm.", &sizing, &[("equity", "AAPL held as is, and at a 15 % volatility target")]);
    md.run("After a day down 2 %", "An event study: the mean return after the event against the mean return after any day.", &events, &[]);
    md.run("The same idea as a rule", "Buy at the open after such a day, hold 5 days. The backtest states the costs it assumed in its result.", &backtest, &[("equity", "Rule against buy and hold, rebased to 100")]);
    if let Some(g) = group {
        md.group("Side by side", "Apple and Microsoft, each over its own history.", g, &[("volatility", "Annual volatility"), ("max_drawdown", "Max drawdown")]);
    }
    md.text("## Limits\n\nOne stock that did well over the period flatters any rule that buys it. Nothing here was tested out of sample.");
    md.save(state, study).await?;
    Ok(())
}

/// A table `Asset` by figure (stored as percents) of a batch, and the same as a CSV piece.
async fn lab_asset_table(state: &crate::AppState, study: Uuid, title: &str, file: &str, columns: &[(&str, &[(String, f64)])]) -> Result<(Uuid, Value)> {
    let assets: Vec<&String> = columns.first().map(|(_, rows)| rows.iter().map(|(t, _)| t).collect()).unwrap_or_default();
    let mut csv = format!("Asset,{}\n", columns.iter().map(|(name, _)| *name).collect::<Vec<_>>().join(","));
    let mut rows = Vec::new();
    for asset in assets {
        let values: Vec<Option<f64>> = columns
            .iter()
            .map(|(_, rows)| rows.iter().find(|(t, _)| t == asset).map(|(_, v)| (v * 10_000.0).round() / 100.0))
            .collect();
        csv.push_str(&format!("{asset},{}\n", values.iter().map(|v| v.map(|v| v.to_string()).unwrap_or_default()).collect::<Vec<_>>().join(",")));
        rows.push(std::iter::once(json!(asset)).chain(values.iter().map(|v| json!(v))).collect::<Vec<_>>());
    }
    let head: Vec<(&str, &str)> = std::iter::once(("Asset", "text")).chain(columns.iter().map(|(name, _)| (*name, "number"))).collect();
    let table = lab_table(state, study, None, title, &head, &rows).await?;
    let piece = lab_api(state, None, "POST", &format!("/api/lab/studies/{study}/pieces/text"), Some(json!({ "name": file, "content": csv }))).await?;
    Ok((table, piece))
}

/// Daily stocks over one common window: what moves together, and how a portfolio splits the
/// risk. By hand, no agent.
async fn lab_diversify(state: &crate::AppState, folder: Uuid, sets: &[hist_store::Dataset]) -> Result<()> {
    let ids: Vec<Uuid> = sets.iter().map(|d| d.id).collect();
    let question = "Which large US stocks move together, and how would a portfolio split its risk between them?";
    let s = lab_study(
        state,
        folder,
        LAB_STUDIES[2],
        question,
        "Example study seeded with the demo. Every asset is read over the same window, set on the universe.",
        &["demo", "equities", "portfolio"],
        LabUniverse {
            name: "US large caps",
            description: "Large US stocks and the S&P 500 fund, on daily bars, over the days they all have.",
            datasets: &ids,
            window: lab_window(sets),
        },
    )
    .await?;
    let study = lab_id(&s)?;
    let (group, comparison) = lab_batch(state, study, "single", &ids, json!({})).await?;
    let similar = lab_run(state, study, None, "similar", &ids[..1], json!({})).await?;
    let basket = lab_run(state, study, None, "basket", &ids, json!({})).await?;
    let portfolio = lab_run(state, study, None, "portfolio", &ids, json!({ "samples": 2000 })).await?;
    let vol = lab_by_asset(&comparison, "volatility");
    let dd = lab_by_asset(&comparison, "max_drawdown");
    let (table, piece) = lab_asset_table(state, study, "Risk by asset", "risk-by-asset.csv", &[("Volatility %", &vol), ("Max drawdown %", &dd)]).await?;
    lab_api(state, None, "POST", &format!("/api/lab/studies/{study}/links"), Some(json!({ "module": "histdata", "kind": "dataset", "object_id": ids[0] }))).await?;

    let mut md = LabReport::new(
        LAB_STUDIES[2],
        question,
        &format!("The risk of each asset is read on daily bars over one common window, so the figures compare. Then come the assets that resemble {}, the basket and the portfolio. Figures by asset in [table:{table}], the same as CSV in [piece:{}].", sets[0].ticker, piece["id"].as_str().unwrap_or_default()),
    );
    if let Some((low, high)) = lab_extremes(&vol) {
        md.text(&format!("## In short\n\nOver the window, {} was the calmest at {:.1} % of annual volatility and {} the most volatile at {:.1} % [group:{group}].", low.0, low.1 * 100.0, high.0, high.1 * 100.0));
    }
    md.group("Risk of each asset", "Annual volatility and worst fall, one bar per asset.", group, &[("volatility", "Annual volatility"), ("max_drawdown", "Max drawdown")]);
    md.run(&format!("What resembles {}", sets[0].ticker), "The score blends the correlation of returns and the distance between the profiles of two assets.", &similar, &[("score", "Similarity score")]);
    md.run("One common factor", "The share of the first component says how much of the basket is one bet on the market. Hierarchical risk parity (HRP) gives less weight to what is volatile or redundant.", &basket, &[("hrp_weights", "HRP weights")]);
    md.run("The portfolio", "Each dot of the cloud is one random mix of the assets. The best Sharpe of the cloud is known only after the fact.", &portfolio, &[("frontier", "Efficient frontier"), ("correlation", "Correlation"), ("risk_parity", "Risk parity weights")]);
    md.text("## Limits\n\nWeights that were best over this window say little about the next one. Correlations rise when markets fall, which is when diversification is needed.");
    md.save(state, study).await?;
    Ok(())
}

/// Hourly pairs over one common window: one rule on each, the event behind it, and what
/// followed a new low. The study has a run scope: weekdays only.
async fn lab_dips(state: &crate::AppState, folder: Uuid, sets: &[hist_store::Dataset]) -> Result<()> {
    let ids: Vec<Uuid> = sets.iter().map(|d| d.id).collect();
    let question = "After an hour down 1.5 % or more, is a crypto pair worth buying for the next 12 hours?";
    let s = lab_study(
        state,
        folder,
        LAB_STUDIES[3],
        question,
        "Example study seeded with the demo. Its run scope keeps the weekdays: see the Universe tab.",
        &["demo", "crypto", "backtest"],
        LabUniverse {
            name: "Crypto hourly",
            description: "Liquid USDT pairs on hourly bars, over the days they all have.",
            datasets: &ids,
            window: lab_window(sets),
        },
    )
    .await?;
    let study = lab_id(&s)?;
    let base = format!("/api/lab/studies/{study}");
    let scope = json!({ "filters": { "weekdays": [1, 2, 3, 4, 5], "timezone": "UTC" } });
    lab_api(state, None, "PATCH", &base, Some(json!({ "run_scope": scope }))).await?;
    let rule = json!({ "source": "condition_hold", "direction": "long", "condition": "big_down", "pct": 1.5, "hold": 12 });
    let (group, _) = lab_batch(state, study, "single", &ids, json!({})).await?;
    let backtest = lab_run(state, study, None, "backtest", &ids, json!({ "strategy": rule })).await?;
    let events = lab_run(state, study, None, "events", &ids[..1], json!({ "condition.kind": "big_down", "condition.pct": 1.5, "horizons": [1, 6, 12, 24], "key_horizon": 12 })).await?;
    let low = json!({ "source": "event", "kind": "new_low", "bars": 50 });
    let scan = lab_run(state, study, None, "signal_scan", &ids, json!({ "signal": low, "horizons": [1, 6, 12] })).await?;
    let by_pair = |key: &str| -> Vec<(String, f64)> {
        let rows = backtest.as_ref().and_then(|r| r["result"]["rows"].as_array());
        rows.into_iter().flatten().filter_map(|r| Some((r["ticker"].as_str()?.to_string(), r[key].as_f64()?))).collect()
    };
    let (ret, hold) = (by_pair("total_return"), by_pair("buy_hold"));
    let (table, piece) = lab_asset_table(state, study, "Rule by asset", "rule-by-asset.csv", &[("Rule %", &ret), ("Buy and hold %", &hold)]).await?;
    lab_api(state, None, "POST", &format!("{base}/links"), Some(json!({ "module": "histdata", "kind": "dataset", "object_id": ids[0] }))).await?;

    let mut md = LabReport::new(
        LAB_STUDIES[3],
        question,
        &format!("The same rule on every pair, over one common window and on weekdays only: the condition is judged at the close of the bar, the entry is at the next open, the exit 12 bars later. Results by asset in [table:{table}], the same as CSV in [piece:{}].", piece["id"].as_str().unwrap_or_default()),
    );
    let beat = ret.iter().filter(|(t, v)| hold.iter().any(|(h, w)| h == t && v > w)).count();
    let won = ret.iter().filter(|(_, v)| *v > 0.0).count();
    if !ret.is_empty() {
        md.text(&format!("## In short\n\nThe rule made money on {won} of {n} pairs and beat buy and hold on {beat} of {n} [table:{table}].", n = ret.len()));
    }
    md.group("Risk of each pair", "How much each pair moves, before any rule: a fixed 1.5 % is a rare hour for one and a common one for another.", group, &[("volatility", "Annual volatility")]);
    md.run("The rule on each pair", "One run of the same rule on every pair, next to holding the pair over the window.", &backtest, &[("equity", "Equity of the rule by pair, rebased to 100")]);
    md.chart(json!({ "table": table, "kind": "bar", "x": "Asset", "y": ["Rule %", "Buy and hold %"], "title": "Rule against buy and hold, in percent" }));
    md.run("The event behind the rule", "The mean return after such an hour against the mean return after any hour, on the first pair.", &events, &[]);
    md.run("Another kind of dip", "Where the price made a new low of 50 bars, and what followed on average. A signal scan reads every bar stored for each pair, so it goes back further than the window of the rule.", &scan, &[("timeline", "Hits over time")]);
    md.text("## Limits\n\nThe window is a few months: one market mood. Hits close to one another share the bars that follow them, so a p-value over many hits looks stronger than it is. The cost assumptions are stated in each result, and a rule this active is sensitive to them.");
    md.save(state, study).await?;
    Ok(())
}
