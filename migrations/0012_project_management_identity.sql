-- Every Project owns exactly one management page.
-- The default backfills existing projects and assigns an ID to future projects.
ALTER TABLE projects
    ADD COLUMN management_id UUID NOT NULL DEFAULT gen_random_uuid();

ALTER TABLE projects
    ADD CONSTRAINT projects_management_id_key UNIQUE (management_id),
    ADD CONSTRAINT projects_id_management_id_key UNIQUE (id, management_id);

-- Preserve existing daily records while associating each with its management page.
ALTER TABLE management_daily_records
    ADD COLUMN management_id UUID;

UPDATE management_daily_records AS records
SET management_id = projects.management_id
FROM projects
WHERE projects.id = records.project_id;

ALTER TABLE management_daily_records
    ALTER COLUMN management_id SET NOT NULL;

ALTER TABLE management_daily_records
    DROP CONSTRAINT IF EXISTS management_daily_records_project_date_key,
    DROP CONSTRAINT IF EXISTS management_daily_records_project_id_record_date_key;

ALTER TABLE management_daily_records
    ADD CONSTRAINT management_daily_records_management_date_key
        UNIQUE (management_id, record_date),
    ADD CONSTRAINT management_daily_records_project_management_fkey
        FOREIGN KEY (project_id, management_id)
        REFERENCES projects (id, management_id)
        ON DELETE CASCADE;

CREATE INDEX idx_management_daily_records_project_id
    ON management_daily_records(project_id);
