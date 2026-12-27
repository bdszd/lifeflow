-- The management module owns the daily records table. Keep the rename data-preserving:
-- PostgreSQL renames the existing table in place; no records or identities are recreated.
ALTER TABLE management_daily_records RENAME TO managements;

ALTER TABLE managements
    RENAME CONSTRAINT management_daily_records_management_date_key
    TO managements_management_date_key;

ALTER TABLE managements
    RENAME CONSTRAINT management_daily_records_project_management_fkey
    TO managements_project_management_fkey;

ALTER INDEX idx_management_daily_records_project_id
    RENAME TO idx_managements_project_id;
