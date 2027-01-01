-- Lab: research studies filed in folders, universes of Hist Data datasets, and the runs of
-- catalog actions (each one an existing Quant endpoint) a study keeps.
--
-- Single-user: no owner scoping. Nothing here references another module's table: a study's
-- Editor folder and a universe's datasets are read where they live, so wiping the Editor or
-- Hist Data never cascades into the Lab, and a vanished target reads as missing.

CREATE TABLE IF NOT EXISTS lab_folders (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name        TEXT        NOT NULL,
    parent_id   UUID REFERENCES lab_folders(id) ON DELETE SET NULL,
    sort        INT         NOT NULL DEFAULT 0,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS lab_folders_parent_idx ON lab_folders (parent_id);

-- `code` is a short slug made from the title at creation, never changed after: it names the
-- study's Editor folder (`Lab/<code>`). `editor_folder_id` is that folder, no foreign key.
CREATE TABLE IF NOT EXISTS lab_studies (
    id                UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    code              TEXT        NOT NULL UNIQUE,
    title             TEXT        NOT NULL,
    question          TEXT        NOT NULL DEFAULT '',
    context           TEXT        NOT NULL DEFAULT '',
    folder_id         UUID REFERENCES lab_folders(id) ON DELETE SET NULL,
    tags              TEXT[]      NOT NULL DEFAULT '{}',
    status            TEXT        NOT NULL DEFAULT 'active' CHECK (status IN ('active', 'archived')),
    editor_folder_id  UUID,
    created_at        TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at        TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS lab_studies_folder_idx ON lab_studies (folder_id);
CREATE INDEX IF NOT EXISTS lab_studies_tags_idx ON lab_studies USING GIN (tags);

CREATE TABLE IF NOT EXISTS lab_universes (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name         TEXT        NOT NULL,
    description  TEXT        NOT NULL DEFAULT '',
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);

-- An ordered reference to a Hist Data dataset (no foreign key: a deleted dataset is shown as
-- missing, not silently dropped).
CREATE TABLE IF NOT EXISTS lab_universe_items (
    universe_id  UUID NOT NULL REFERENCES lab_universes(id) ON DELETE CASCADE,
    dataset_id   UUID NOT NULL,
    position     INT  NOT NULL,
    PRIMARY KEY (universe_id, dataset_id)
);

CREATE TABLE IF NOT EXISTS lab_study_universes (
    study_id     UUID NOT NULL REFERENCES lab_studies(id) ON DELETE CASCADE,
    universe_id  UUID NOT NULL REFERENCES lab_universes(id) ON DELETE CASCADE,
    position     INT  NOT NULL,
    PRIMARY KEY (study_id, universe_id)
);
CREATE INDEX IF NOT EXISTS lab_study_universes_universe_idx ON lab_study_universes (universe_id);

-- One execution of a catalog action. `result` is the endpoint's JSON as it answered.
CREATE TABLE IF NOT EXISTS lab_runs (
    id           UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    study_id     UUID        NOT NULL REFERENCES lab_studies(id) ON DELETE CASCADE,
    action_id    TEXT        NOT NULL,
    actor        TEXT        NOT NULL DEFAULT 'user',
    dataset_ids  UUID[]      NOT NULL DEFAULT '{}',
    params       JSONB       NOT NULL DEFAULT '{}'::jsonb,
    status       TEXT        NOT NULL DEFAULT 'running' CHECK (status IN ('running', 'done', 'error')),
    error        TEXT,
    result       JSONB,
    started_at   TIMESTAMPTZ NOT NULL DEFAULT now(),
    finished_at  TIMESTAMPTZ,
    duration_ms  BIGINT
);
CREATE INDEX IF NOT EXISTS lab_runs_study_idx ON lab_runs (study_id, started_at DESC);
