CREATE EXTENSION IF NOT EXISTS pgcrypto;

CREATE TABLE projects (
 id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
 name VARCHAR(200) NOT NULL,
 description TEXT,
 outline TEXT,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
 archived_at TIMESTAMPTZ
);
CREATE INDEX idx_projects_updated_at ON projects(updated_at DESC);

CREATE TABLE activities (
 id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
 project_id UUID REFERENCES projects(id) ON DELETE SET NULL,
 title VARCHAR(300) NOT NULL,
 content TEXT,
 start_at TIMESTAMPTZ,
 end_at TIMESTAMPTZ,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
 CONSTRAINT activities_valid_time_range CHECK (start_at IS NULL OR end_at IS NULL OR end_at >= start_at)
);
CREATE INDEX idx_activities_project_start ON activities(project_id,start_at DESC);
CREATE INDEX idx_activities_start_at ON activities(start_at DESC);

CREATE TABLE marks (
 id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
 project_id UUID NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
 activity_id UUID REFERENCES activities(id) ON DELETE SET NULL,
 title VARCHAR(300) NOT NULL,
 content TEXT,
 marked_at TIMESTAMPTZ,
 created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
 updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);
CREATE INDEX idx_marks_project_marked_at ON marks(project_id,marked_at DESC);
