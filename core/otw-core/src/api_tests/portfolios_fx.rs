//! A portfolio operation asks the FX job for the rate of its own day.
//!
//! The carry-forward read answers for any date once one older rate is stored, so a stray row
//! could price two years of operations without anyone noticing. These pin the two pieces that
//! stop that: an operation day files a pending task unless a rate is stored for it, and a task
//! counts as resolved only when that day (or the few before it) has a rate.

use sqlx::PgPool;
use time::macros::date;

use otw_store::journal_fx;
use otw_store::portfolios as store;

async fn pending(pool: &PgPool) -> Vec<(time::Date, String)> {
    sqlx::query_as("SELECT pending_date, quote FROM journal_fx_pending ORDER BY 1, 2")
        .fetch_all(pool)
        .await
        .unwrap()
}

#[sqlx::test(migrations = "../otw-store/migrations")]
#[cfg_attr(not(feature = "pg-tests"), ignore = "needs Postgres: set DATABASE_URL and run with --features pg-tests")]
async fn operation_days_without_their_own_rate_are_requested(pool: PgPool) {
    let pf = store::create_portfolio(&pool, "FX", "", "CHF").await.unwrap();
    let etf = store::add_asset(&pool, pf.id, "etf", "yahoo", "SXRL.DE", "SXRL.DE", "", "EUR").await.unwrap();
    for day in [date!(2024 - 12 - 03), date!(2025 - 06 - 03)] {
        store::add_operation(&pool, pf.id, Some(etf.id), "buy", day, 1.0, 100.0, 0.0, "", None).await.unwrap();
    }
    // One old rate: the carry-forward read now answers for both days, and must not count.
    let old = vec![("EUR".to_string(), 0.92), ("CHF".to_string(), 0.91)];
    journal_fx::upsert_rates(&pool, date!(2023 - 03 - 31), &old, "frankfurter").await.unwrap();
    assert!(journal_fx::usd_rate_on(&pool, "EUR", date!(2025 - 06 - 03)).await.unwrap().is_some());
    assert!(!journal_fx::has_rate_near(&pool, "EUR", date!(2025 - 06 - 03)).await.unwrap());

    assert_eq!(store::request_fx(&pool, pf.id).await.unwrap(), 4, "both currencies, both days");
    assert_eq!(store::request_fx(&pool, pf.id).await.unwrap(), 0, "filed once");

    // The Monday before a Tuesday operation is that day's rate; the task is resolved.
    journal_fx::upsert_rates(&pool, date!(2024 - 12 - 02), &old, "frankfurter").await.unwrap();
    assert!(journal_fx::has_rate_near(&pool, "EUR", date!(2024 - 12 - 03)).await.unwrap());
    sqlx::query("DELETE FROM journal_fx_pending").execute(&pool).await.unwrap();
    store::request_fx(&pool, pf.id).await.unwrap();
    assert_eq!(
        pending(&pool).await,
        vec![(date!(2025 - 06 - 03), "CHF".to_string()), (date!(2025 - 06 - 03), "EUR".to_string())],
    );
}
