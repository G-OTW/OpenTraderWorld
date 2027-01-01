-- Chart AI shortcuts: a saved prompt plus a strict output format, run from the chart against
-- an LLM provider over the stored bars of a pane. The run itself persists nothing.
CREATE TABLE histviz_ai_shortcuts (
    id                 UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name               TEXT NOT NULL,
    prompt             TEXT NOT NULL,
    output_kind        TEXT NOT NULL CHECK (output_kind IN ('levels', 'points', 'ohlc', 'drawings')),
    style              JSONB NOT NULL DEFAULT '{}'::jsonb,
    bars               INT NOT NULL DEFAULT 200,
    include_indicators BOOLEAN NOT NULL DEFAULT FALSE,
    provider_id        UUID REFERENCES agent_providers(id) ON DELETE SET NULL,
    model              TEXT NOT NULL DEFAULT '',
    skill_id           UUID REFERENCES agent_skills(id) ON DELETE SET NULL,
    skill_text         TEXT NOT NULL DEFAULT '',
    params             JSONB NOT NULL DEFAULT '{}'::jsonb,
    created_at         TIMESTAMPTZ NOT NULL DEFAULT now(),
    updated_at         TIMESTAMPTZ NOT NULL DEFAULT now()
);
