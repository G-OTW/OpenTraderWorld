-- Lab: a universe names instruments (provider, asset type, ticker, timeframe) and the widest
-- window to hold, instead of datasets already stored: the bars are downloaded when a study
-- runs. A study carries its own run scope (a narrower window, sessions, exclusions).

ALTER TABLE lab_universes
    ADD COLUMN IF NOT EXISTS date_from  TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS date_until TIMESTAMPTZ;

ALTER TABLE lab_universe_items
    ADD COLUMN IF NOT EXISTS id            UUID NOT NULL DEFAULT gen_random_uuid(),
    ADD COLUMN IF NOT EXISTS provider      TEXT,
    ADD COLUMN IF NOT EXISTS asset_type    TEXT,
    ADD COLUMN IF NOT EXISTS ticker        TEXT,
    ADD COLUMN IF NOT EXISTS timeframe     TEXT,
    -- The connector the download spends. NULL = the provider's default one.
    ADD COLUMN IF NOT EXISTS connector_id  UUID,
    -- The window the last download was asked for, and its jobs (histdata_jobs).
    ADD COLUMN IF NOT EXISTS fetched_from  TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS fetched_until TIMESTAMPTZ,
    ADD COLUMN IF NOT EXISTS job_ids       UUID[] NOT NULL DEFAULT '{}';

UPDATE lab_universe_items i
   SET provider = d.provider, asset_type = d.asset_type, ticker = d.ticker, timeframe = d.timeframe
  FROM histdata_datasets d
 WHERE d.id = i.dataset_id;

-- An item whose dataset is gone names nothing any more.
DELETE FROM lab_universe_items WHERE provider IS NULL;

ALTER TABLE lab_universe_items
    DROP CONSTRAINT IF EXISTS lab_universe_items_pkey,
    DROP COLUMN IF EXISTS dataset_id,
    ALTER COLUMN provider   SET NOT NULL,
    ALTER COLUMN asset_type SET NOT NULL,
    ALTER COLUMN ticker     SET NOT NULL,
    ALTER COLUMN timeframe  SET NOT NULL,
    ADD PRIMARY KEY (id),
    ADD CONSTRAINT lab_universe_items_instrument
        UNIQUE (universe_id, provider, asset_type, ticker, timeframe);

ALTER TABLE lab_studies
    ADD COLUMN IF NOT EXISTS run_scope JSONB NOT NULL DEFAULT '{}'::jsonb;
