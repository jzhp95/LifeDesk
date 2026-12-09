-- Phase 2 schema (v0.2): categories, tags, budgets, tasks, reminders, and expanded journal_entries
CREATE TABLE IF NOT EXISTS categories (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL CHECK(length(trim(name)) > 0),
    kind TEXT NOT NULL CHECK(kind IN ('income', 'expense')),
    parent_id TEXT REFERENCES categories(id) ON DELETE RESTRICT,
    archived_at TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

-- Rebuild journal_entries to add category_id and expand kind CHECK constraint
PRAGMA foreign_keys = OFF;

CREATE TABLE journal_entries_new (
    id TEXT PRIMARY KEY,
    kind TEXT NOT NULL CHECK(kind IN ('opening', 'adjustment', 'income', 'expense', 'transfer', 'refund', 'reversal', 'general')),
    occurred_on TEXT NOT NULL,
    note TEXT,
    category_id TEXT REFERENCES categories(id) ON DELETE RESTRICT,
    status TEXT NOT NULL CHECK(status IN ('draft', 'posted', 'void')),
    source_key TEXT UNIQUE,
    reversal_of TEXT REFERENCES journal_entries_new(id) ON DELETE RESTRICT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

INSERT INTO journal_entries_new (id, kind, occurred_on, note, category_id, status, source_key, reversal_of, created_at)
SELECT id, kind, occurred_on, note, NULL, status, source_key, reversal_of, created_at
FROM journal_entries;

DROP TABLE journal_entries;
ALTER TABLE journal_entries_new RENAME TO journal_entries;

CREATE INDEX IF NOT EXISTS ix_journal_date ON journal_entries(occurred_on, status);
CREATE INDEX IF NOT EXISTS ix_journal_category ON journal_entries(category_id, occurred_on);

PRAGMA foreign_keys = ON;

CREATE TABLE IF NOT EXISTS tags (
    id TEXT PRIMARY KEY,
    name TEXT NOT NULL UNIQUE CHECK(length(trim(name)) > 0)
);

CREATE TABLE IF NOT EXISTS entry_tags (
    entry_id TEXT NOT NULL REFERENCES journal_entries(id) ON DELETE CASCADE,
    tag_id TEXT NOT NULL REFERENCES tags(id) ON DELETE RESTRICT,
    PRIMARY KEY (entry_id, tag_id)
);

CREATE TABLE IF NOT EXISTS budgets (
    id TEXT PRIMARY KEY,
    category_id TEXT NOT NULL REFERENCES categories(id) ON DELETE RESTRICT,
    period_start TEXT NOT NULL,
    period_end TEXT NOT NULL,
    currency TEXT NOT NULL CHECK(length(currency) = 3),
    limit_minor INTEGER NOT NULL CHECK(typeof(limit_minor) = 'integer' AND limit_minor >= 0),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(category_id, period_start, period_end, currency)
);

CREATE TABLE IF NOT EXISTS tasks (
    id TEXT PRIMARY KEY,
    title TEXT NOT NULL CHECK(length(trim(title)) > 0),
    parent_id TEXT REFERENCES tasks(id) ON DELETE RESTRICT,
    priority TEXT NOT NULL DEFAULT 'normal' CHECK(priority IN ('low', 'normal', 'high', 'urgent')),
    due_on TEXT,
    status TEXT NOT NULL DEFAULT 'open' CHECK(status IN ('open', 'done')),
    recurrence_json TEXT,
    completed_at TEXT,
    archived_at TEXT,
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE INDEX IF NOT EXISTS ix_tasks_due ON tasks(status, due_on);

CREATE TABLE IF NOT EXISTS reminders (
    id TEXT PRIMARY KEY,
    source_type TEXT NOT NULL,
    source_id TEXT NOT NULL,
    occurrence_key TEXT NOT NULL,
    due_at TEXT NOT NULL,
    title TEXT NOT NULL,
    status TEXT NOT NULL DEFAULT 'pending' CHECK(status IN ('pending', 'done', 'dismissed')),
    created_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    UNIQUE(source_type, source_id, occurrence_key)
);

CREATE INDEX IF NOT EXISTS ix_reminders_due ON reminders(status, due_at);
