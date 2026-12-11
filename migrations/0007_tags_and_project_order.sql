ALTER TABLE projects ADD COLUMN sort_order BIGINT NOT NULL DEFAULT 0;

WITH ordered AS (
    SELECT id, ROW_NUMBER() OVER (ORDER BY created_at ASC, id ASC) - 1 AS position
    FROM projects
)
UPDATE projects AS p SET sort_order = ordered.position
FROM ordered WHERE p.id = ordered.id;

CREATE TABLE tags (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    name VARCHAR(80) NOT NULL,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    CONSTRAINT tags_name_unique UNIQUE (name)
);

CREATE TABLE project_tags (
    project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
    tag_id UUID NOT NULL REFERENCES tags(id) ON DELETE CASCADE,
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    PRIMARY KEY (project_id, tag_id)
);

CREATE INDEX idx_project_tags_tag_id ON project_tags(tag_id);
ALTER TABLE tags ADD COLUMN name_key TEXT GENERATED ALWAYS AS (lower(name)) STORED;
CREATE UNIQUE INDEX idx_tags_name_key ON tags(name_key);
