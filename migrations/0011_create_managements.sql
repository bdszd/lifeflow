CREATE TABLE managements (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    management_id UUID NOT NULL REFERENCES projects(management) ON DELETE CASCADE,
    record_date DATE NOT NULL,
    note TEXT NOT NULL DEFAULT '',
    elements TEXT[] NOT NULL DEFAULT ARRAY[]::TEXT[],
    summary TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT managements_management_date_unique UNIQUE (management_id, record_date)
);
