use crate::auth::{GoogleDriveCredentials, decrypt_credentials, encrypt_credentials, refresh_access_token};
use crate::connectors::traits::StorageConnector;
use crate::connectors::{GoogleDriveConfig, GoogleDriveConnector, LocalConnector};
use crate::db::google_accounts;
use crate::error::{AppError, Result};
use chrono::Utc;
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

            let credentials_json = decrypt_credentials(&account.encrypted_credentials)
                .map_err(|e| AppError::DecryptionError(e.to_string()))?;

            let mut credentials: GoogleDriveCredentials = serde_json::from_str(&credentials_json)
                .map_err(|e| AppError::SerializationError(e.to_string()))?;

            let now = Utc::now();
            if credentials.expires_at.le(&now) {
                credentials.access_token = refresh_access_token(&credentials.refresh_token.clone().unwrap_or(String::from(""))).await?;
                let credentials_as_json_string = serde_json::to_string(&credentials).map_err(|e| AppError::SerializationError(e.to_string()));

                let encrypted_credentials = encrypt_credentials(&credentials_as_json_string.unwrap_or("".to_string())).unwrap_or("".to_string());
                google_accounts::update_credentials(pool, config.google_account_id, &encrypted_credentials).await?;
            }


            let connector = GoogleDriveConnector::new(
                credentials.access_token,
                &config.folder_id,
            )
            .await?;

            Ok(Box::new(connector))
        },
        _ => Err(AppError::InvalidConnectorType(connector_type.to_string())),
    }
}
