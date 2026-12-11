CREATE TABLE project_outline_versions (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    version INTEGER NOT NULL CHECK (version > 0),
    content TEXT NOT NULL DEFAULT '',
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (project_id, version)
);

INSERT INTO project_outline_versions (project_id, version, content, created_at, updated_at)
SELECT id, 1, COALESCE(outline, ''), created_at, updated_at
FROM projects;
