-- Lab, round 8.
--
-- `lab_runs.group_id`: the runs one batch made (one action over several datasets) share it,
-- so the batch reads back as one comparison. No foreign key: a group is only that shared id.
-- `lab_studies.template_id`: the study template a study was started from (a static list in
-- `otw-core`, `lab::templates`), kept for the page; null for a blank study.

ALTER TABLE lab_runs ADD COLUMN IF NOT EXISTS group_id UUID;
CREATE INDEX IF NOT EXISTS lab_runs_group_idx ON lab_runs (group_id) WHERE group_id IS NOT NULL;

ALTER TABLE lab_studies ADD COLUMN IF NOT EXISTS template_id TEXT;
