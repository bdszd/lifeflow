CREATE TABLE IF NOT EXISTS management_daily_records (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    record_date DATE NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    elements TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    summary TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT management_daily_records_project_date_key UNIQUE (project_id, record_date)
);

-- The (project_id, record_date) unique constraint already provides the index
-- needed by project/day lookups, including descending date scans. Avoid creating
-- a duplicate index when this migration adopts a table created before SQLx recorded it.
