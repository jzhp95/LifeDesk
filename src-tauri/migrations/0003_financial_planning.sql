-- Phase 3 schema (v0.3): credit cards, investments, assets, net worth, loans, housing fund
CREATE TABLE IF NOT EXISTS credit_cards (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE RESTRICT,
    issuer TEXT NOT NULL CHECK(length(trim(issuer)) > 0),
    last4 TEXT CHECK(last4 IS NULL OR length(last4) = 4),
    limit_minor INTEGER NOT NULL CHECK(typeof(limit_minor) = 'integer' AND limit_minor >= 0),
    temporary_limit_minor INTEGER CHECK(temporary_limit_minor IS NULL OR temporary_limit_minor >= 0),
    temporary_until TEXT,
    billing_day INTEGER NOT NULL CHECK(billing_day BETWEEN 1 AND 31),
    due_day INTEGER NOT NULL CHECK(due_day BETWEEN 1 AND 31),
    annual_fee_minor INTEGER CHECK(annual_fee_minor IS NULL OR annual_fee_minor >= 0),
    waiver_rule TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS card_statements (
    id TEXT PRIMARY KEY,
    card_id TEXT NOT NULL REFERENCES credit_cards(id) ON DELETE RESTRICT,
    period_start TEXT NOT NULL,
    period_end TEXT NOT NULL,
    due_on TEXT NOT NULL,
    total_minor INTEGER NOT NULL,
    min_payment_minor INTEGER,
    paid_minor INTEGER NOT NULL DEFAULT 0,
    status TEXT NOT NULL DEFAULT 'open' CHECK(status IN ('open', 'partial', 'paid')),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(card_id, period_end)
);

CREATE TABLE IF NOT EXISTS card_payments (
    statement_id TEXT NOT NULL REFERENCES card_statements(id) ON DELETE RESTRICT,
    entry_id TEXT NOT NULL REFERENCES journal_entries(id) ON DELETE RESTRICT,
    amount_minor INTEGER NOT NULL CHECK(amount_minor > 0),
    PRIMARY KEY (statement_id, entry_id)
);

CREATE TABLE IF NOT EXISTS instruments (
    id TEXT PRIMARY KEY,
    code TEXT,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    kind TEXT NOT NULL CHECK(kind IN ('fund', 'stock', 'etf', 'bond', 'other')),
    currency TEXT NOT NULL CHECK(length(currency) = 3),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(code, kind)
);

CREATE TABLE IF NOT EXISTS investment_trades (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
    instrument_id TEXT NOT NULL REFERENCES instruments(id) ON DELETE RESTRICT,
    kind TEXT NOT NULL CHECK(kind IN ('buy', 'sell', 'dividend', 'fee')),
    trade_on TEXT NOT NULL,
    quantity_decimal TEXT NOT NULL,
    price_decimal TEXT NOT NULL,
    amount_minor INTEGER NOT NULL,
    fee_minor INTEGER NOT NULL DEFAULT 0 CHECK(fee_minor >= 0),
    entry_id TEXT UNIQUE REFERENCES journal_entries(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS ix_trade_holdings ON investment_trades(account_id, instrument_id, trade_on);

CREATE TABLE IF NOT EXISTS quotes (
    instrument_id TEXT NOT NULL REFERENCES instruments(id) ON DELETE RESTRICT,
    quoted_on TEXT NOT NULL,
    source TEXT NOT NULL,
    price_decimal TEXT NOT NULL,
    fetched_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    PRIMARY KEY (instrument_id, quoted_on, source)
);

CREATE TABLE IF NOT EXISTS investment_plans (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
    instrument_id TEXT NOT NULL REFERENCES instruments(id) ON DELETE RESTRICT,
    amount_minor INTEGER NOT NULL CHECK(amount_minor > 0),
    rule_json TEXT NOT NULL,
    active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS plan_executions (
    id TEXT PRIMARY KEY,
    plan_id TEXT NOT NULL REFERENCES investment_plans(id) ON DELETE RESTRICT,
    occurrence_key TEXT NOT NULL,
    trade_id TEXT REFERENCES investment_trades(id) ON DELETE RESTRICT,
    status TEXT NOT NULL CHECK(status IN ('executed', 'skipped')),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(plan_id, occurrence_key)
);

CREATE TABLE IF NOT EXISTS assets (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    kind TEXT NOT NULL CHECK(kind IN ('property', 'vehicle', 'collectible', 'other')),
    currency TEXT NOT NULL CHECK(length(currency) = 3),
    linked_account_id TEXT UNIQUE REFERENCES accounts(id) ON DELETE RESTRICT,
    archived_at TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS valuations (
    asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE RESTRICT,
    valued_on TEXT NOT NULL,
    amount_minor INTEGER NOT NULL CHECK(amount_minor >= 0),
    source TEXT,
    PRIMARY KEY (asset_id, valued_on)
);

CREATE TABLE IF NOT EXISTS exchange_rates (
    base_currency TEXT NOT NULL CHECK(length(base_currency) = 3),
    quote_currency TEXT NOT NULL CHECK(length(quote_currency) = 3),
    quoted_on TEXT NOT NULL,
    rate_decimal TEXT NOT NULL,
    source TEXT,
    PRIMARY KEY (base_currency, quote_currency, quoted_on)
);

CREATE TABLE IF NOT EXISTS net_worth_snapshots (
    id TEXT PRIMARY KEY,
    valued_on TEXT NOT NULL,
    base_currency TEXT NOT NULL CHECK(length(base_currency) = 3),
    assets_minor INTEGER NOT NULL,
    liabilities_minor INTEGER NOT NULL,
    net_worth_minor INTEGER NOT NULL,
    coverage_json TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(valued_on, base_currency)
);

CREATE TABLE IF NOT EXISTS loans (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    account_id TEXT NOT NULL UNIQUE REFERENCES accounts(id) ON DELETE RESTRICT,
    asset_id TEXT REFERENCES assets(id) ON DELETE RESTRICT,
    principal_minor INTEGER NOT NULL CHECK(principal_minor > 0),
    annual_rate_decimal TEXT NOT NULL,
    months INTEGER NOT NULL CHECK(months > 0),
    method TEXT NOT NULL CHECK(method IN ('equal_principal', 'equal_payment')),
    start_on TEXT NOT NULL,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS loan_rate_changes (
    id TEXT PRIMARY KEY,
    loan_id TEXT NOT NULL REFERENCES loans(id) ON DELETE RESTRICT,
    effective_on TEXT NOT NULL,
    annual_rate_decimal TEXT NOT NULL,
    UNIQUE(loan_id, effective_on)
);

CREATE TABLE IF NOT EXISTS loan_payments (
    id TEXT PRIMARY KEY,
    loan_id TEXT NOT NULL REFERENCES loans(id) ON DELETE RESTRICT,
    paid_on TEXT NOT NULL,
    principal_minor INTEGER NOT NULL CHECK(principal_minor >= 0),
    interest_minor INTEGER NOT NULL CHECK(interest_minor >= 0),
    fee_minor INTEGER NOT NULL DEFAULT 0 CHECK(fee_minor >= 0),
    entry_id TEXT UNIQUE REFERENCES journal_entries(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS housing_events (
    id TEXT PRIMARY KEY,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
    kind TEXT NOT NULL CHECK(kind IN ('personal_deposit', 'employer_deposit', 'withdrawal', 'interest')),
    occurred_on TEXT NOT NULL,
    amount_minor INTEGER NOT NULL CHECK(amount_minor > 0),
    note TEXT,
    entry_id TEXT UNIQUE REFERENCES journal_entries(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);
