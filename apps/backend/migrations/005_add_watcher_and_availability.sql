ALTER TABLE storage_units ADD COLUMN watcher_enabled BOOLEAN NOT NULL DEFAULT 0;
ALTER TABLE storage_units ADD COLUMN is_available BOOLEAN NOT NULL DEFAULT 1;
ALTER TABLE storage_units ADD COLUMN last_checked_at TIMESTAMP;
ALTER TABLE storage_units ADD COLUMN availability_error TEXT;

CREATE INDEX idx_storage_units_availability ON storage_units(is_available, watcher_enabled);
