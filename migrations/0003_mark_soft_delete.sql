ALTER TABLE marks
    ADD COLUMN deleted_at TIMESTAMPTZ;

CREATE INDEX idx_marks_deleted_at
    ON marks (deleted_at)
    WHERE deleted_at IS NOT NULL;
