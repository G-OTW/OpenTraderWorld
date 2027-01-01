-- Lab, links and pieces.
--
-- `lab_links`: the registry of the objects of other modules a study created or consulted.
-- The object itself stays where it lives (no foreign key into its module): its name, whether
-- it still exists and the page that opens it are read from that module at read time. `label`
-- is the name it had when linked, shown only once the object is gone. `object_id` is text so
-- any module's id fits.
--
-- `lab_pieces`: files a study keeps (uploads, web downloads, exports). The bytes live on disk
-- under the upload dir, `lab/<study id>/<piece id>`; `mime` is what the server sniffed from
-- them, never what the sender declared.

CREATE TABLE IF NOT EXISTS lab_links (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    study_id    UUID        NOT NULL REFERENCES lab_studies(id) ON DELETE CASCADE,
    module      TEXT        NOT NULL,
    kind        TEXT        NOT NULL,
    object_id   TEXT        NOT NULL,
    label       TEXT        NOT NULL DEFAULT '',
    temporary   BOOLEAN     NOT NULL DEFAULT false,
    created_by  TEXT        NOT NULL DEFAULT 'user' CHECK (created_by IN ('user', 'agent', 'subagent')),
    run_id      UUID REFERENCES lab_runs(id) ON DELETE SET NULL,
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now(),
    UNIQUE (study_id, module, kind, object_id)
);
CREATE INDEX IF NOT EXISTS lab_links_run_idx ON lab_links (run_id);
CREATE INDEX IF NOT EXISTS lab_links_object_idx ON lab_links (module, kind, object_id);

CREATE TABLE IF NOT EXISTS lab_pieces (
    id          UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    study_id    UUID        NOT NULL REFERENCES lab_studies(id) ON DELETE CASCADE,
    run_id      UUID REFERENCES lab_runs(id) ON DELETE SET NULL,
    name        TEXT        NOT NULL,
    kind        TEXT        NOT NULL CHECK (kind IN ('upload', 'web', 'export', 'script')),
    mime        TEXT        NOT NULL,
    size        BIGINT      NOT NULL,
    source_url  TEXT,
    fetched_at  TIMESTAMPTZ,
    created_by  TEXT        NOT NULL DEFAULT 'user' CHECK (created_by IN ('user', 'agent', 'subagent')),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS lab_pieces_study_idx ON lab_pieces (study_id, created_at DESC);
