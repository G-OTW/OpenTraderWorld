-- Backtest never read a broker account nor sent a notification: the grant id is removed
-- from both pickers, and stored grants that named it go with it. An account or channel
-- left with no row receives nothing, which is what the backtest grant already gave it.
DELETE FROM broker_account_modules WHERE module = 'backtest';
DELETE FROM channel_modules WHERE module = 'backtest';
