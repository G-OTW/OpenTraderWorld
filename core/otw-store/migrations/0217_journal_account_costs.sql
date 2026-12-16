-- Journal: account-level costs and credits that belong to no single trade (margin
-- interest, currency conversion fees, financing, other charges or credits). They do not
-- touch a trade's P&L: the breakdown reports them beside it as an adjusted figure.
-- `amount` is signed in `currency`: negative = a cost, positive = a credit.
CREATE TABLE IF NOT EXISTS journal_account_costs (
    id          UUID PRIMARY KEY,
    category_id UUID NOT NULL REFERENCES journal_categories(id) ON DELETE CASCADE,
    kind        TEXT NOT NULL DEFAULT 'other'
                CHECK (kind IN ('interest', 'fx_conversion', 'financing', 'other')),
    amount      DOUBLE PRECISION NOT NULL DEFAULT 0,
    currency    TEXT NOT NULL DEFAULT 'USD',
    note        TEXT,
    occurred_at TIMESTAMPTZ NOT NULL DEFAULT now(),
    created_at  TIMESTAMPTZ NOT NULL DEFAULT now()
);
CREATE INDEX IF NOT EXISTS idx_journal_account_costs_cat
    ON journal_account_costs(category_id, occurred_at);
