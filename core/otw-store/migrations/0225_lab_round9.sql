-- Lab, round 9.
--
-- `lab_links.group_id`: the batch (the `lab_runs.group_id` its runs share) a saved
-- comparison table was made from, so the batch answers its table and is not saved twice.
-- No foreign key: a group is only that shared id.

ALTER TABLE lab_links ADD COLUMN IF NOT EXISTS group_id UUID;
CREATE INDEX IF NOT EXISTS lab_links_group_idx ON lab_links (group_id) WHERE group_id IS NOT NULL;

-- Percents are typed as percents from this round on (2 means 2 %); runs stored before kept
-- the fraction the Quant endpoint read (0.02). The parameters whose unit changed, per action
-- (`otw-core` `lab::actions`, unit `PercentAsFraction`), are multiplied by 100 so a stored
-- run reads and re-runs as it ran:
--   single: confidence | stats, portfolio, regression: risk_free | voltarget: target |
--   events: condition.pct (stored under the dotted key, or nested as condition.pct) |
--   kelly: win_rate | ruin: win_rate, risk, ruin.
-- Only JSON numbers are touched. Every such value was a fraction before this round (the
-- endpoints refused or misread anything else), so no value needs telling apart. Agent runs
-- (`agent`), code runs (`code`) and every other action are not touched. The migration runs
-- once, which is what keeps this step from applying twice.

UPDATE lab_runs SET params = jsonb_set(params, '{confidence}', to_jsonb((params->>'confidence')::numeric * 100))
 WHERE action_id = 'single' AND jsonb_typeof(params->'confidence') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{risk_free}', to_jsonb((params->>'risk_free')::numeric * 100))
 WHERE action_id IN ('stats', 'portfolio', 'regression') AND jsonb_typeof(params->'risk_free') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{target}', to_jsonb((params->>'target')::numeric * 100))
 WHERE action_id = 'voltarget' AND jsonb_typeof(params->'target') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{condition.pct}', to_jsonb((params->>'condition.pct')::numeric * 100))
 WHERE action_id = 'events' AND jsonb_typeof(params->'condition.pct') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{condition,pct}', to_jsonb((params#>>'{condition,pct}')::numeric * 100))
 WHERE action_id = 'events' AND jsonb_typeof(params#>'{condition,pct}') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{win_rate}', to_jsonb((params->>'win_rate')::numeric * 100))
 WHERE action_id IN ('kelly', 'ruin') AND jsonb_typeof(params->'win_rate') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{risk}', to_jsonb((params->>'risk')::numeric * 100))
 WHERE action_id = 'ruin' AND jsonb_typeof(params->'risk') = 'number';

UPDATE lab_runs SET params = jsonb_set(params, '{ruin}', to_jsonb((params->>'ruin')::numeric * 100))
 WHERE action_id = 'ruin' AND jsonb_typeof(params->'ruin') = 'number';
