ALTER TABLE activities
    ADD COLUMN deleted_at TIMESTAMPTZ;

CREATE INDEX idx_activities_deleted_at
    ON activities (deleted_at)
    WHERE deleted_at IS NOT NULL;
