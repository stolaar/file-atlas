use sqlx::{Pool, Sqlite};
use crate::error::Result;
use crate::connectors::traits::FileEntry;

pub async fn insert_file_batch(
    pool: &Pool<Sqlite>,
    storage_unit_id: i64,
    files: &[FileEntry],
) -> Result<()> {
    if files.is_empty() {
        return Ok(());
    }

    let mut tx = pool.begin().await?;

    for file in files {
        sqlx::query(
            r#"
            INSERT INTO files (
                storage_unit_id, file_path, file_name, file_extension,
                size_bytes, modified_at, created_at, is_directory,
                permissions, mime_type
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(storage_unit_id, file_path) DO UPDATE SET
                file_name = excluded.file_name,
                file_extension = excluded.file_extension,
                size_bytes = excluded.size_bytes,
                modified_at = excluded.modified_at,
                is_directory = excluded.is_directory,
                permissions = excluded.permissions,
                mime_type = excluded.mime_type,
                indexed_at = CURRENT_TIMESTAMP
            "#
        )
        .bind(storage_unit_id)
        .bind(&file.path)
        .bind(&file.name)
        .bind(&file.extension)
        .bind(file.size_bytes)
        .bind(file.modified_at)
        .bind(file.created_at)
        .bind(file.is_directory)
        .bind(&file.permissions)
        .bind(&file.mime_type)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

pub async fn delete_files_for_storage_unit(pool: &Pool<Sqlite>, storage_unit_id: i64) -> Result<()> {
    sqlx::query("DELETE FROM files WHERE storage_unit_id = ?")
        .bind(storage_unit_id)
        .execute(pool)
        .await?;

    Ok(())
}

#[allow(dead_code)]
pub async fn get_file_count(pool: &Pool<Sqlite>, storage_unit_id: i64) -> Result<i64> {
    let count: (i64,) = sqlx::query_as(
        "SELECT COUNT(*) FROM files WHERE storage_unit_id = ?"
    )
    .bind(storage_unit_id)
    .fetch_one(pool)
    .await?;

    Ok(count.0)
}

pub async fn get_recent_files(pool: &Pool<Sqlite>, limit: i64) -> Result<Vec<crate::db::models::SearchResult>> {
    use crate::db::models::{SearchResult, FileMetadata};

    #[derive(sqlx::FromRow)]
    struct FileWithStorageName {
        id: i64,
        storage_unit_id: i64,
        file_path: String,
        file_name: String,
        file_extension: Option<String>,
        size_bytes: i64,
        modified_at: chrono::DateTime<chrono::Utc>,
        created_at: Option<chrono::DateTime<chrono::Utc>>,
        is_directory: bool,
        permissions: String,
        mime_type: Option<String>,
        indexed_at: chrono::DateTime<chrono::Utc>,
        storage_unit_name: String,
        storage_unit_type: String,
    }

    let rows: Vec<FileWithStorageName> = sqlx::query_as(
        r#"
        SELECT f.*, s.name as storage_unit_name, s.connector_type as storage_unit_type
        FROM files f
        INNER JOIN storage_units s ON f.storage_unit_id = s.id
        WHERE (f.is_directory = 0 AND
               LENGTH(SUBSTR(f.file_path, LENGTH(RTRIM(s.root_path, '/')) + 1)) -
               LENGTH(REPLACE(SUBSTR(f.file_path, LENGTH(RTRIM(s.root_path, '/')) + 1), '/', '')) = 1)
           OR (f.is_directory = 1 AND
               LENGTH(SUBSTR(f.file_path, LENGTH(RTRIM(s.root_path, '/')) + 1)) -
               LENGTH(REPLACE(SUBSTR(f.file_path, LENGTH(RTRIM(s.root_path, '/')) + 1), '/', '')) = 1)
        ORDER BY f.indexed_at DESC
        LIMIT ?
        "#
    )
    .bind(limit)
    .fetch_all(pool)
    .await?;

    let results: Vec<SearchResult> = rows
        .into_iter()
        .map(|row| {
            let file = FileMetadata {
                id: row.id,
                storage_unit_id: row.storage_unit_id,
                file_path: row.file_path,
                file_name: row.file_name,
                file_extension: row.file_extension,
                size_bytes: row.size_bytes,
                modified_at: row.modified_at,
                created_at: row.created_at,
                is_directory: row.is_directory,
                permissions: row.permissions,
                mime_type: row.mime_type,
                indexed_at: row.indexed_at,
            };

            SearchResult {
                file,
                storage_unit_name: row.storage_unit_name,
                storage_unit_type: row.storage_unit_type,
                score: 0.0,
            }
        })
        .collect();

    Ok(results)
}

pub async fn get_folder_children(pool: &Pool<Sqlite>, file_id: i64) -> Result<Vec<crate::db::models::SearchResult>> {
    use crate::db::models::{SearchResult, FileMetadata};

    #[derive(sqlx::FromRow)]
    struct FileWithStorageName {
        id: i64,
        storage_unit_id: i64,
        file_path: String,
        file_name: String,
        file_extension: Option<String>,
        size_bytes: i64,
        modified_at: chrono::DateTime<chrono::Utc>,
        created_at: Option<chrono::DateTime<chrono::Utc>>,
        is_directory: bool,
        permissions: String,
        mime_type: Option<String>,
        indexed_at: chrono::DateTime<chrono::Utc>,
        storage_unit_name: String,
        storage_unit_type: String,
    }

    let parent: Option<FileWithStorageName> = sqlx::query_as(
        r#"
        SELECT f.*, s.name as storage_unit_name, s.connector_type as storage_unit_type
        FROM files f
        INNER JOIN storage_units s ON f.storage_unit_id = s.id
        WHERE f.id = ?
        "#
    )
    .bind(file_id)
    .fetch_optional(pool)
    .await?;

    let parent = parent.ok_or_else(|| crate::error::AppError::NotFound("Folder not found".to_string()))?;

    if !parent.is_directory {
        return Err(crate::error::AppError::InvalidInput("Not a directory".to_string()));
    }

    let parent_path = if parent.file_path.ends_with('/') {
        parent.file_path.clone()
    } else {
        format!("{}/", parent.file_path)
    };

    let rows: Vec<FileWithStorageName> = sqlx::query_as(
        r#"
        SELECT f.*, s.name as storage_unit_name, s.connector_type as storage_unit_type
        FROM files f
        INNER JOIN storage_units s ON f.storage_unit_id = s.id
        WHERE f.storage_unit_id = ?
        AND f.file_path LIKE ?
        AND f.file_path NOT LIKE ?
        AND f.id != ?
        ORDER BY f.is_directory DESC, f.file_name ASC
        "#
    )
    .bind(parent.storage_unit_id)
    .bind(format!("{}%", parent_path))
    .bind(format!("{}%/%", parent_path))
    .bind(file_id)
    .fetch_all(pool)
    .await?;

    let results: Vec<SearchResult> = rows
        .into_iter()
        .map(|row| {
            let file = FileMetadata {
                id: row.id,
                storage_unit_id: row.storage_unit_id,
                file_path: row.file_path,
                file_name: row.file_name,
                file_extension: row.file_extension,
                size_bytes: row.size_bytes,
                modified_at: row.modified_at,
                created_at: row.created_at,
                is_directory: row.is_directory,
                permissions: row.permissions,
                mime_type: row.mime_type,
                indexed_at: row.indexed_at,
            };

            SearchResult {
                file,
                storage_unit_name: row.storage_unit_name,
                storage_unit_type: row.storage_unit_type,
                score: 0.0,
            }
        })
        .collect();

    Ok(results)
}
