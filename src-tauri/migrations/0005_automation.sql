-- Phase 5 schema (v0.5): job_runs for idempotent automation and audit
CREATE TABLE IF NOT EXISTS job_runs (
    id TEXT PRIMARY KEY,
    job_name TEXT NOT NULL,
    occurrence_key TEXT NOT NULL,
    status TEXT NOT NULL CHECK(status IN ('running', 'succeeded', 'failed', 'skipped_offline')),
    started_at TEXT NOT NULL DEFAULT CURRENT_TIMESTAMP,
    finished_at TEXT,
    error_code TEXT,
    UNIQUE(job_name, occurrence_key)
);

CREATE INDEX IF NOT EXISTS ix_job_runs_started ON job_runs(started_at DESC);
