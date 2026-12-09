-- Phase 4 schema (v0.4): subscriptions, tax, vehicles, health
CREATE TABLE IF NOT EXISTS subscriptions (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    currency TEXT NOT NULL CHECK(length(currency) = 3),
    amount_minor INTEGER NOT NULL CHECK(typeof(amount_minor) = 'integer' AND amount_minor >= 0),
    rule_json TEXT NOT NULL,
    next_on TEXT NOT NULL,
    auto_renew INTEGER NOT NULL DEFAULT 0 CHECK(auto_renew IN (0, 1)),
    active INTEGER NOT NULL DEFAULT 1 CHECK(active IN (0, 1)),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS tax_records (
    id TEXT PRIMARY KEY,
    tax_year INTEGER NOT NULL,
    tax_month INTEGER CHECK(tax_month IS NULL OR tax_month BETWEEN 1 AND 12),
    kind TEXT NOT NULL CHECK(kind IN ('salary', 'bonus', 'deduction', 'paid_tax')),
    amount_minor INTEGER NOT NULL CHECK(typeof(amount_minor) = 'integer' AND amount_minor >= 0),
    note TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS tax_policies (
    tax_year INTEGER NOT NULL,
    region TEXT NOT NULL,
    version TEXT NOT NULL,
    policy_json TEXT NOT NULL,
    source TEXT,
    PRIMARY KEY (tax_year, region, version)
);

-- Default CN 2026 comprehensive income tax brackets (annual, in minor units = CNY * 100)
INSERT OR IGNORE INTO tax_policies (tax_year, region, version, policy_json, source) VALUES (
    2026,
    'CN',
    '2026.1',
    '{"standardDeductionMinor":6000000,"brackets":[{"upToMinor":3600000,"rate":"0.03","quickDeductionMinor":0},{"upToMinor":14400000,"rate":"0.10","quickDeductionMinor":252000},{"upToMinor":30000000,"rate":"0.20","quickDeductionMinor":1692000},{"upToMinor":42000000,"rate":"0.25","quickDeductionMinor":3192000},{"upToMinor":66000000,"rate":"0.30","quickDeductionMinor":5292000},{"upToMinor":96000000,"rate":"0.35","quickDeductionMinor":8592000},{"upToMinor":null,"rate":"0.45","quickDeductionMinor":18192000}]}',
    'builtin-cn-individual-income-tax'
);

CREATE TABLE IF NOT EXISTS vehicles (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    asset_id TEXT UNIQUE REFERENCES assets(id) ON DELETE RESTRICT,
    archived_at TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS vehicle_events (
    id TEXT PRIMARY KEY,
    vehicle_id TEXT NOT NULL REFERENCES vehicles(id) ON DELETE RESTRICT,
    kind TEXT NOT NULL CHECK(kind IN ('fuel', 'maintenance', 'insurance', 'inspection', 'other')),
    occurred_on TEXT NOT NULL,
    odometer_km_decimal TEXT,
    liters_decimal TEXT,
    cost_minor INTEGER CHECK(cost_minor IS NULL OR cost_minor >= 0),
    entry_id TEXT UNIQUE REFERENCES journal_entries(id) ON DELETE RESTRICT,
    next_due_on TEXT,
    note TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS ix_vehicle_events ON vehicle_events(vehicle_id, occurred_on);

CREATE TABLE IF NOT EXISTS health_metrics (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    unit TEXT NOT NULL CHECK(length(trim(unit)) > 0),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS health_records (
    id TEXT PRIMARY KEY,
    metric_id TEXT NOT NULL REFERENCES health_metrics(id) ON DELETE RESTRICT,
    recorded_at TEXT NOT NULL,
    value_decimal TEXT NOT NULL,
    note TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS ix_health_records ON health_records(metric_id, recorded_at);
