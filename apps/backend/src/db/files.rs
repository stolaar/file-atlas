use sqlx::{Pool, Sqlite};
use crate::error::Result;
use crate::connectors::traits::FileEntry;
use crate::db::models::FileMetadata;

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
                permissions, mime_type, parent_file_path
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(storage_unit_id, file_path) DO UPDATE SET
                file_name = excluded.file_name,
                file_extension = excluded.file_extension,
                size_bytes = excluded.size_bytes,
                modified_at = excluded.modified_at,
                is_directory = excluded.is_directory,
                permissions = excluded.permissions,
                mime_type = excluded.mime_type,
                parent_file_path = excluded.parent_file_path,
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
        .bind(&file.parent_file_path)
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

pub async fn get_recent_files(
    pool: &Pool<Sqlite>,
    limit: i64,
    cursor: Option<i64>,
    storage_unit_ids: Option<Vec<i64>>,
    file_extensions: Option<Vec<String>>,
) -> Result<Vec<crate::db::models::SearchResult>> {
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
        parent_file_path: Option<String>,
        storage_unit_name: String,
        storage_unit_type: String,
    }

    let mut sql = String::from(
        r#"
        SELECT f.*, s.name as storage_unit_name, s.connector_type as storage_unit_type
        FROM files f
        INNER JOIN storage_units s ON f.storage_unit_id = s.id
        WHERE (f.parent_file_path = s.root_path OR (f.parent_file_path IS NULL AND s.connector_type != 'local'))
        "#
    );

    if let Some(cursor_id) = cursor {
        sql.push_str(&format!(" AND f.id < {}", cursor_id));
    }

    if let Some(ref unit_ids) = storage_unit_ids {
        if !unit_ids.is_empty() {
            let ids = unit_ids.iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
                .join(",");
            sql.push_str(&format!(" AND f.storage_unit_id IN ({})", ids));
        }
    }

    if let Some(ref extensions) = file_extensions {
        if !extensions.is_empty() {
            let exts = extensions.iter()
                .map(|e| format!("'{}'", e.replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(",");
            sql.push_str(&format!(" AND f.file_extension IN ({})", exts));
        }
    }

    sql.push_str(" ORDER BY f.indexed_at DESC, f.id DESC");
    sql.push_str(&format!(" LIMIT {}", limit));

    let rows: Vec<FileWithStorageName> = sqlx::query_as(&sql)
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
                parent_file_path: row.parent_file_path,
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

pub async fn get_folder_children(
    pool: &Pool<Sqlite>,
    file_id: i64,
    limit: i64,
    cursor: Option<i64>,
    file_extensions: Option<Vec<String>>,
) -> Result<Vec<crate::db::models::SearchResult>> {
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
        parent_file_path: Option<String>,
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

    let mut sql = String::from(
        r#"
        SELECT f.*, s.name as storage_unit_name, s.connector_type as storage_unit_type
        FROM files f
        INNER JOIN storage_units s ON f.storage_unit_id = s.id
        WHERE f.storage_unit_id = ?
        AND f.parent_file_path = ?
        AND f.id != ?
        AND f.file_name NOT LIKE '.%'
        "#
    );

    if let Some(cursor_id) = cursor {
        sql.push_str(&format!(" AND f.id > {}", cursor_id));
    }

    if let Some(ref extensions) = file_extensions {
        if !extensions.is_empty() {
            let exts = extensions.iter()
                .map(|e| format!("'{}'", e.replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(",");
            sql.push_str(&format!(" AND (f.is_directory = 1 OR f.file_extension IN ({}))", exts));
        }
    }

    sql.push_str(" ORDER BY f.is_directory DESC, f.file_name ASC, f.id ASC");
    sql.push_str(&format!(" LIMIT {}", limit));

    let rows: Vec<FileWithStorageName> = sqlx::query_as(&sql)
    .bind(parent.storage_unit_id)
    .bind(&parent.file_path)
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
                parent_file_path: row.parent_file_path,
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

pub async fn insert_file_batch_metadata(
    pool: &Pool<Sqlite>,
    files: &[FileMetadata],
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
                permissions, mime_type, parent_file_path
            ) VALUES (?, ?, ?, ?, ?, ?, ?, ?, ?, ?, ?)
            ON CONFLICT(storage_unit_id, file_path) DO UPDATE SET
                file_name = excluded.file_name,
                file_extension = excluded.file_extension,
                size_bytes = excluded.size_bytes,
                modified_at = excluded.modified_at,
                is_directory = excluded.is_directory,
                permissions = excluded.permissions,
                mime_type = excluded.mime_type,
                parent_file_path = excluded.parent_file_path,
                indexed_at = CURRENT_TIMESTAMP
            "#
        )
        .bind(file.storage_unit_id)
        .bind(&file.file_path)
        .bind(&file.file_name)
        .bind(&file.file_extension)
        .bind(file.size_bytes)
        .bind(file.modified_at)
        .bind(file.created_at)
        .bind(file.is_directory)
        .bind(&file.permissions)
        .bind(&file.mime_type)
        .bind(&file.parent_file_path)
        .execute(&mut *tx)
        .await?;
    }

    tx.commit().await?;

    Ok(())
}

pub async fn delete_file_by_path(
    pool: &Pool<Sqlite>,
    storage_unit_id: i64,
    file_path: &str,
) -> Result<()> {
    sqlx::query("DELETE FROM files WHERE storage_unit_id = ? AND file_path = ?")
        .bind(storage_unit_id)
        .bind(file_path)
        .execute(pool)
        .await?;

    Ok(())
}

pub async fn delete_files_by_paths(
    pool: &Pool<Sqlite>,
    storage_unit_id: i64,
    file_paths: &[String],
) -> Result<()> {
    if file_paths.is_empty() {
        return Ok(());
    }

    let mut tx = pool.begin().await?;

    for file_path in file_paths {
        sqlx::query("DELETE FROM files WHERE storage_unit_id = ? AND file_path = ?")
            .bind(storage_unit_id)
            .bind(file_path)
            .execute(&mut *tx)
            .await?;
    }

    tx.commit().await?;

    Ok(())
}

pub async fn update_file_path(
    pool: &Pool<Sqlite>,
    storage_unit_id: i64,
    old_path: &str,
    new_path: &str,
) -> Result<()> {
    sqlx::query(
        "UPDATE files SET file_path = ?, indexed_at = CURRENT_TIMESTAMP WHERE storage_unit_id = ? AND file_path = ?"
    )
    .bind(new_path)
    .bind(storage_unit_id)
    .bind(old_path)
    .execute(pool)
    .await?;

    Ok(())
}
