-- Portfolio Tracker: OKX as a price source for the override.
--
-- The symbol typed for it is the OKX instId, used as written: "BTC-USDT" (spot, last trade)
-- or "BTC-USDT-SWAP" (perpetual, the venue's mark price).
ALTER TABLE portfolio_assets DROP CONSTRAINT IF EXISTS portfolio_assets_spot_provider_check;
ALTER TABLE portfolio_assets ADD CONSTRAINT portfolio_assets_spot_provider_check
    CHECK (spot_provider IS NULL OR spot_provider IN
        ('coingecko', 'yahoo', 'binance', 'kraken', 'coinbase', 'okx'));
