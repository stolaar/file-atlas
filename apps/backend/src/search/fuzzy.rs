use sqlx::{Pool, Sqlite};
use crate::db::models::{SearchQuery, SearchResult, FileMetadata};
use crate::error::Result;

pub async fn search_files(pool: &Pool<Sqlite>, query: SearchQuery) -> Result<Vec<SearchResult>> {
    let search_term = query.query.to_lowercase();
    let limit = query.limit.unwrap_or(100);

    let mut sql = String::from(
        r#"
        SELECT f.*, s.name as storage_unit_name, s.connector_type as storage_unit_type
        FROM files f
        INNER JOIN storage_units s ON f.storage_unit_id = s.id
        WHERE f.id IN (
            SELECT rowid FROM files_fts WHERE files_fts MATCH ?
        )
        AND f.file_name NOT LIKE '.%'
        "#
    );

    if let Some(cursor) = query.cursor {
        sql.push_str(&format!(" AND f.id > {}", cursor));
    }

    if let Some(ref unit_ids) = query.storage_unit_ids {
        if !unit_ids.is_empty() {
            let ids = unit_ids.iter()
                .map(|id| id.to_string())
                .collect::<Vec<_>>()
                .join(",");
            sql.push_str(&format!(" AND f.storage_unit_id IN ({})", ids));
        }
    }

    if let Some(ref extensions) = query.file_extensions {
        if !extensions.is_empty() {
            let exts = extensions.iter()
                .map(|e| format!("'{}'", e.replace('\'', "''")))
                .collect::<Vec<_>>()
                .join(",");
            sql.push_str(&format!(" AND f.file_extension IN ({})", exts));
        }
    }

    if let Some(min_size) = query.min_size {
        sql.push_str(&format!(" AND f.size_bytes >= {}", min_size));
    }

    if let Some(max_size) = query.max_size {
        sql.push_str(&format!(" AND f.size_bytes <= {}", max_size));
    }

    sql.push_str(" ORDER BY f.id ASC");
    sql.push_str(&format!(" LIMIT {}", limit));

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

    let rows: Vec<FileWithStorageName> = sqlx::query_as(&sql)
        .bind(&search_term)
        .fetch_all(pool)
        .await?;

    let mut results: Vec<SearchResult> = rows
        .into_iter()
        .map(|row| {
            let file = FileMetadata {
                id: row.id,
                storage_unit_id: row.storage_unit_id,
                file_path: row.file_path.clone(),
                file_name: row.file_name.clone(),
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

            let score = calculate_score(&search_term, &row.file_name, &row.file_path);

            SearchResult {
                file,
                storage_unit_name: row.storage_unit_name,
                storage_unit_type: row.storage_unit_type,
                score,
            }
        })
        .collect();

    results.sort_by(|a, b| {
        b.score.partial_cmp(&a.score).unwrap()
            .then_with(|| a.file.id.cmp(&b.file.id))
    });

    Ok(results)
}

fn calculate_score(query: &str, file_name: &str, file_path: &str) -> f64 {
    let file_name_lower = file_name.to_lowercase();
    let file_path_lower = file_path.to_lowercase();

    if file_name_lower == query {
        return 1.0;
    }

    if file_name_lower.starts_with(query) {
        return 0.9;
    }

    if file_name_lower.contains(query) {
        return 0.7;
    }

    if file_path_lower.contains(query) {
        return 0.6;
    }

    if has_character_sequence(&file_name_lower, query) {
        return 0.5;
    }

    0.3
}

fn has_character_sequence(text: &str, pattern: &str) -> bool {
    let mut pattern_chars = pattern.chars();
    let mut current_char = match pattern_chars.next() {
        Some(c) => c,
        None => return true,
    };

    for text_char in text.chars() {
        if text_char == current_char {
            current_char = match pattern_chars.next() {
                Some(c) => c,
                None => return true,
            };
        }
    }

    false
}
