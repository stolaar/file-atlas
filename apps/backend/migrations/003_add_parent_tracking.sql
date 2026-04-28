ALTER TABLE files ADD COLUMN parent_file_path TEXT;

CREATE INDEX IF NOT EXISTS idx_files_parent ON files(parent_file_path);
