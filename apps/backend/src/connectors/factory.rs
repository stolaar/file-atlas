use crate::connectors::traits::StorageConnector;
use crate::connectors::{GoogleDriveConfig, GoogleDriveConnector, LocalConnector};
use crate::db::google_accounts;
use crate::error::{AppError, Result};
use sqlx::SqlitePool;

pub async fn create_connector(
    connector_type: &str,
    config_json: &str,
    _root_path: &str,
    pool: &SqlitePool,
) -> Result<Box<dyn StorageConnector>> {
    match connector_type {
        "local" => Ok(Box::new(LocalConnector::new())),
        "gdrive" => {
            let config: GoogleDriveConfig = serde_json::from_str(config_json)
                .map_err(|e| AppError::SerializationError(e.to_string()))?;

            let account = google_accounts::get_account(pool, config.google_account_id).await?;

            let connector = GoogleDriveConnector::new(
                &account.encrypted_credentials,
                &config.folder_id,
            )
            .await?;

            Ok(Box::new(connector))
        },
        _ => Err(AppError::InvalidConnectorType(connector_type.to_string())),
    }
}
