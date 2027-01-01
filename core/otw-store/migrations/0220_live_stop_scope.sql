-- The live stop's scope: the assets it closes and blocks (none listed: the whole account), and
-- whether the limit then counts the whole account's result or the listed assets' alone.
ALTER TABLE broker_risk_limits
    ADD COLUMN loss_symbols    TEXT[]  NOT NULL DEFAULT '{}',
    ADD COLUMN loss_on_account BOOLEAN NOT NULL DEFAULT FALSE;

-- The assets a halt holds; NULL: every one of the account's.
ALTER TABLE trading_halts ADD COLUMN symbols TEXT[];

-- What an instrument held when the loss period started was worth then: the result of the
-- period is counted from that price.
CREATE TABLE broker_period_prices (
    account_id   UUID        NOT NULL REFERENCES broker_accounts(id) ON DELETE CASCADE,
    period_start TIMESTAMPTZ NOT NULL,
    symbol       TEXT        NOT NULL,
    price        NUMERIC     NOT NULL,
    PRIMARY KEY (account_id, period_start, symbol)
);
