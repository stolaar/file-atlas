CREATE TABLE IF NOT EXISTS storage_units (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    name TEXT NOT NULL,
    connector_type TEXT NOT NULL CHECK(connector_type IN ('local', 'gdrive', 's3')),
    root_path TEXT NOT NULL,
    config TEXT NOT NULL DEFAULT '{}',
    last_indexed_at TIMESTAMP,
    status TEXT NOT NULL DEFAULT 'active' CHECK(status IN ('active', 'paused', 'error')),
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    updated_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP
);

CREATE TABLE IF NOT EXISTS excluded_paths (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    storage_unit_id INTEGER NOT NULL,
    path_pattern TEXT NOT NULL,
    created_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (storage_unit_id) REFERENCES storage_units(id) ON DELETE CASCADE
);

CREATE TABLE IF NOT EXISTS files (
    id INTEGER PRIMARY KEY AUTOINCREMENT,
    storage_unit_id INTEGER NOT NULL,
    file_path TEXT NOT NULL,
    file_name TEXT NOT NULL,
    file_extension TEXT,
    size_bytes INTEGER NOT NULL,
    modified_at TIMESTAMP NOT NULL,
    created_at TIMESTAMP,
    is_directory BOOLEAN NOT NULL DEFAULT 0,
    permissions TEXT NOT NULL DEFAULT '',
    mime_type TEXT,
    indexed_at TIMESTAMP NOT NULL DEFAULT CURRENT_TIMESTAMP,
    FOREIGN KEY (storage_unit_id) REFERENCES storage_units(id) ON DELETE CASCADE,
    UNIQUE(storage_unit_id, file_path)
);

CREATE INDEX IF NOT EXISTS idx_files_storage_unit ON files(storage_unit_id);
CREATE INDEX IF NOT EXISTS idx_files_extension ON files(file_extension);
CREATE INDEX IF NOT EXISTS idx_files_size ON files(size_bytes);
CREATE INDEX IF NOT EXISTS idx_files_modified ON files(modified_at);

CREATE VIRTUAL TABLE IF NOT EXISTS files_fts USING fts5(
    file_path,
    file_name,
    content='files',
    content_rowid='id'
);

CREATE TRIGGER IF NOT EXISTS files_ai AFTER INSERT ON files BEGIN
    INSERT INTO files_fts(rowid, file_path, file_name)
    VALUES (new.id, new.file_path, new.file_name);
END;

CREATE TRIGGER IF NOT EXISTS files_ad AFTER DELETE ON files BEGIN
    DELETE FROM files_fts WHERE rowid = old.id;
END;

CREATE TRIGGER IF NOT EXISTS files_au AFTER UPDATE ON files BEGIN
    UPDATE files_fts
    SET file_path = new.file_path, file_name = new.file_name
    WHERE rowid = new.id;
END;

CREATE TRIGGER IF NOT EXISTS update_storage_unit_timestamp
AFTER UPDATE ON storage_units
FOR EACH ROW
BEGIN
    UPDATE storage_units SET updated_at = CURRENT_TIMESTAMP WHERE id = NEW.id;
END;
