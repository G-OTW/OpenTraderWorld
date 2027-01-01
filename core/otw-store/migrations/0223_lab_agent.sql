-- Lab, the agent of a study: detached runs of the one agent loop, their events, and the
-- per-study settings they start from.
--
-- An agent run is a `lab_runs` row (action `agent`), so links, pieces and cleanup by run
-- work for it unchanged; what only an agent run has sits in `lab_agent_runs`, one row each.
-- Its turns are ordinary agent messages in a conversation of kind `lab`: the conversation
-- is the resume state, nothing else is kept per step.

-- A Lab run's conversation is the Lab's: the chat lists only `chat` ones.
ALTER TABLE agent_conversations
    ADD COLUMN kind TEXT NOT NULL DEFAULT 'chat' CHECK (kind IN ('chat', 'lab'));

-- What a billed turn was spent on, stamped on the row like model, provider and persona
-- (0119), so the usage breakdown tells the Lab's spend from the chat's whatever changes later.
ALTER TABLE agent_messages
    ADD COLUMN source TEXT NOT NULL DEFAULT 'chat';

-- `agent_settings`: the study's agent settings, validated by the API. `notes_doc_id` and
-- `report_doc_id`: the Editor pages `Notes` and `Report` in the study's Editor folder, no
-- foreign key (the Editor owns them; a vanished page is made again).
ALTER TABLE lab_studies
    ADD COLUMN agent_settings JSONB NOT NULL DEFAULT '{}'::jsonb,
    ADD COLUMN notes_doc_id   UUID,
    ADD COLUMN report_doc_id  UUID;

-- `paused`, `stopped` and `interrupted` are agent run states; a process restart turns a
-- `running` agent run into `interrupted`.
ALTER TABLE lab_runs DROP CONSTRAINT lab_runs_status_check;
ALTER TABLE lab_runs ADD CONSTRAINT lab_runs_status_check
    CHECK (status IN ('running', 'done', 'error', 'paused', 'stopped', 'interrupted'));
-- The agent run that started this run (an action run, or a sub-agent run).
ALTER TABLE lab_runs
    ADD COLUMN parent_run_id UUID REFERENCES lab_runs(id) ON DELETE SET NULL;
CREATE INDEX IF NOT EXISTS lab_runs_parent_idx ON lab_runs (parent_run_id);

CREATE TABLE IF NOT EXISTS lab_agent_runs (
    run_id             UUID PRIMARY KEY REFERENCES lab_runs(id) ON DELETE CASCADE,
    root_run_id        UUID        NOT NULL REFERENCES lab_runs(id) ON DELETE CASCADE,
    role               TEXT        NOT NULL CHECK (role IN ('main', 'subagent')),
    conversation_id    UUID        NOT NULL REFERENCES agent_conversations(id) ON DELETE CASCADE,
    goal               TEXT        NOT NULL,
    -- A sub-agent's task and the parent's tool call that spawned it (later lot).
    task               JSONB,
    spawn_tool_use_id  TEXT,
    -- The effective settings the run started from.
    settings           JSONB       NOT NULL DEFAULT '{}'::jsonb,
    rounds             INT         NOT NULL DEFAULT 0,
    -- The model and provider the last segment resolved to.
    model              TEXT        NOT NULL DEFAULT '',
    provider_id        UUID REFERENCES agent_providers(id) ON DELETE SET NULL,
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS lab_agent_runs_root_idx ON lab_agent_runs (root_run_id);
CREATE UNIQUE INDEX IF NOT EXISTS lab_agent_runs_conv_idx ON lab_agent_runs (conversation_id);

-- Every event a run's feed keeps, under its root run. Text deltas are only streamed.
CREATE TABLE IF NOT EXISTS lab_agent_events (
    id           BIGSERIAL   PRIMARY KEY,
    root_run_id  UUID        NOT NULL REFERENCES lab_runs(id) ON DELETE CASCADE,
    run_id       UUID        NOT NULL REFERENCES lab_runs(id) ON DELETE CASCADE,
    kind         TEXT        NOT NULL,
    data         JSONB       NOT NULL,
    created_at   TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS lab_agent_events_root_idx ON lab_agent_events (root_run_id, id);
