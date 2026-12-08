-- Foundation schema (v0.1): forward-only migration
CREATE TABLE IF NOT EXISTS settings (
    key TEXT PRIMARY KEY,
    value_json TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS accounts (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    kind TEXT NOT NULL CHECK(kind IN ('asset', 'liability', 'income', 'expense', 'equity')),
    subtype TEXT NOT NULL CHECK(length(trim(subtype)) > 0),
    currency TEXT NOT NULL CHECK(length(currency) = 3),
    is_system INTEGER NOT NULL DEFAULT 0 CHECK(is_system IN (0, 1)),
    archived_at TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS journal_entries (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK(kind IN ('opening', 'adjustment', 'general')),
    occurred_on TEXT NOT NULL,
    note TEXT,
    status TEXT NOT NULL CHECK(status IN ('draft', 'posted', 'void')),
    source_key TEXT UNIQUE,
    reversal_of TEXT REFERENCES journal_entries(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS postings (
    id TEXT PRIMARY KEY,
    entry_id TEXT NOT NULL REFERENCES journal_entries(id) ON DELETE RESTRICT,
    account_id TEXT NOT NULL REFERENCES accounts(id) ON DELETE RESTRICT,
    amount_minor INTEGER NOT NULL CHECK(typeof(amount_minor) = 'integer' AND amount_minor <> 0)
);

CREATE INDEX IF NOT EXISTS ix_postings_account ON postings(account_id, entry_id);
CREATE INDEX IF NOT EXISTS ix_journal_date ON journal_entries(occurred_on, status);

CREATE TABLE IF NOT EXISTS audit_events (
    id TEXT PRIMARY KEY,
    action TEXT NOT NULL,
    entity_type TEXT,
    entity_id TEXT,
    occurred_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    metadata_json TEXT
);
