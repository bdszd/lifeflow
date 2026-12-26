ALTER TABLE projects
    ADD COLUMN management UUID NOT NULL DEFAULT gen_random_uuid();

ALTER TABLE projects
    ADD CONSTRAINT projects_management_unique UNIQUE (management);
