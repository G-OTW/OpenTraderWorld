-- The loss limit, watched live when the user asks: reached, the account halts as before, and
-- its working orders are cancelled and its positions closed at the market.
ALTER TABLE broker_risk_limits ADD COLUMN max_loss_flatten BOOLEAN NOT NULL DEFAULT FALSE;
