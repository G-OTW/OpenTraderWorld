-- The connector an asset's daily bars are downloaded from. NULL follows the live price
-- source, so the source picked for auto-refresh is the source of the history as well: a
-- Yahoo ticker is downloaded from Yahoo, not from whichever granted broker sorts first.
ALTER TABLE portfolio_assets ADD COLUMN IF NOT EXISTS hist_provider TEXT;
