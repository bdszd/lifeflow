CREATE TABLE management_daily_records (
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

CREATE INDEX idx_management_daily_records_project_date
    ON management_daily_records(project_id, record_date DESC);
