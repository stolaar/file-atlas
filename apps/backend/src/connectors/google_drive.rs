use crate::auth::{decrypt_credentials, GoogleDriveCredentials};
use crate::connectors::traits::{FileEntry, StorageConnector};
use crate::error::{AppError, Result};
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashSet;
use std::fmt::Debug;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GoogleDriveConfig {
    pub google_account_id: i64,
    pub folder_id: String,
    pub folder_name: String,
}

pub struct GoogleDriveConnector {
    client: reqwest::Client,
    access_token: String,
    folder_id: String,
}

impl GoogleDriveConnector {
    pub async fn new(encrypted_credentials: &str, folder_id: &str) -> Result<Self> {
        let credentials_json = decrypt_credentials(encrypted_credentials)
            .map_err(|e| AppError::DecryptionError(e.to_string()))?;

        let credentials: GoogleDriveCredentials = serde_json::from_str(&credentials_json)
            .map_err(|e| AppError::SerializationError(e.to_string()))?;

        let client = reqwest::Client::new();

        println!("Credentials {:?}", credentials);

        Ok(Self {
            client,
            access_token: credentials.access_token,
            folder_id: folder_id.to_string(),
        })
    }

    async fn list_files_recursive(
        &self,
        folder_id: &str,
        excluded_patterns: &[String],
        collected_files: &mut Vec<FileEntry>,
        visited_folders: &mut HashSet<String>,
    ) -> Result<()> {
        if visited_folders.contains(folder_id) {
            return Ok(());
        }
        visited_folders.insert(folder_id.to_string());

        #[derive(Deserialize, Debug)]
        struct DriveFile {
            id: Option<String>,
            name: Option<String>,
            #[serde(rename = "mimeType")]
            mime_type: Option<String>,
            size: Option<String>,
            #[serde(rename = "modifiedTime")]
            modified_time: Option<String>,
            #[serde(rename = "createdTime")]
            created_time: Option<String>,
        }
        #[derive(Deserialize)]
        struct GoogleError {
            code: i64,
            message: String
        }

        #[derive(Deserialize)]
        struct FileList {
            error: Option<GoogleError>,
            files: Option<Vec<DriveFile>>,
            #[serde(rename = "nextPageToken")]
            next_page_token: Option<String>,
        }

        let mut page_token: Option<String> = None;

        loop {
            let mut url = format!(
                "https://www.googleapis.com/drive/v3/files?\
                q='{}'+in+parents+and+trashed=false&\
                fields=nextPageToken,files(id,name,mimeType,size,modifiedTime,createdTime)&\
                pageSize=1000",
                folder_id
            );

            if let Some(token) = &page_token {
                url.push_str(&format!("&pageToken={}", token));
            }
            println!("page token {} {}", url, self.access_token);

            let response = self
                .client
                .get(&url)
                .bearer_auth(&self.access_token)
                .send()
                .await
                .map_err(|e| {
                    println!("error happened {}", e.to_string());
                   return AppError::NetworkError(e.to_string())
                })?;

            let file_list: FileList = response
                .json()
                .await
                .map_err(|e| {
                    println!("error happened {}", e.to_string());
                   return AppError::NetworkError(e.to_string())
                })?;

            let err = file_list.error.unwrap_or(GoogleError{code: 200, message: String::from("")});
            println!("file list size {} {}", err.message, err.code);

            if let Some(files) = file_list.files {
                println!("got files");
                for file in files {
                    println!("Got file {:?} ", file);
                    let file_id = file.id.unwrap_or_default();
                    let file_name = file.name.unwrap_or_default();
                    let mime_type = file.mime_type.clone().unwrap_or_default();
                    let is_folder = mime_type == "application/vnd.google-apps.folder";

                    let full_path = format!("{}/{}", folder_id, file_name);

                    if self.should_exclude(&full_path, excluded_patterns) {
                        continue;
                    }

                    if is_folder {
                        Box::pin(self.list_files_recursive(
                            &file_id,
                            excluded_patterns,
                            collected_files,
                            visited_folders,
                        ))
                        .await?;
                    } else {
                        let size_bytes = file
                            .size
                            .and_then(|s| s.parse::<i64>().ok())
                            .unwrap_or(0);

                        let modified_at = file
                            .modified_time
                            .as_deref()
                            .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                            .map(|dt| dt.with_timezone(&Utc))
                            .unwrap_or_else(Utc::now);

                        let created_at = file
                            .created_time
                            .as_deref()
                            .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
                            .map(|dt| dt.with_timezone(&Utc));

                        let extension = std::path::Path::new(&file_name)
                            .extension()
                            .and_then(|ext| ext.to_str())
                            .map(|s| s.to_string());

                        collected_files.push(FileEntry {
                            path: file_id.clone(),
                            name: file_name,
                            extension,
                            size_bytes,
                            modified_at,
                            created_at,
                            is_directory: false,
                            permissions: "read".to_string(),
                            mime_type: Some(mime_type),
                        });
                    }
                }
            }

            page_token = file_list.next_page_token;
            if page_token.is_none() {
                break;
            }
        }

        Ok(())
    }
}

#[async_trait]
impl StorageConnector for GoogleDriveConnector {
    fn connector_type(&self) -> &str {
        "gdrive"
    }

    async fn validate(&self) -> Result<()> {
        let url = format!(
            "https://www.googleapis.com/drive/v3/files/{}?fields=id,name,mimeType",
            self.folder_id
        );

        self.client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| AppError::ConnectorValidation(format!("Failed to validate folder access: {}", e)))?;

        Ok(())
    }

    async fn list_files(&self, root_path: &str, excluded_patterns: &[String]) -> Result<Vec<FileEntry>> {
        let mut collected_files = Vec::new();
        let mut visited_folders = HashSet::new();

        let folder_id_to_use = if root_path.is_empty() || root_path == "/" {
            &self.folder_id
        } else {
            root_path
        };

        println!("List files recursive {}", folder_id_to_use);
        self.list_files_recursive(
            folder_id_to_use,
            excluded_patterns,
            &mut collected_files,
            &mut visited_folders,
        )
        .await?;

        Ok(collected_files)
    }

    async fn get_file_metadata(&self, file_id: &str) -> Result<FileEntry> {
        #[derive(Deserialize)]
        struct DriveFile {
            id: Option<String>,
            name: Option<String>,
            #[serde(rename = "mimeType")]
            mime_type: Option<String>,
            size: Option<String>,
            #[serde(rename = "modifiedTime")]
            modified_time: Option<String>,
            #[serde(rename = "createdTime")]
            created_time: Option<String>,
        }

        let url = format!(
            "https://www.googleapis.com/drive/v3/files/{}?fields=id,name,mimeType,size,modifiedTime,createdTime",
            file_id
        );

        let response = self
            .client
            .get(&url)
            .bearer_auth(&self.access_token)
            .send()
            .await
            .map_err(|e| AppError::NetworkError(e.to_string()))?;

        let file: DriveFile = response
            .json()
            .await
            .map_err(|e| AppError::NotFound(format!("File not found: {}", e)))?;

        let file_name = file.name.unwrap_or_default();
        let mime_type = file.mime_type.clone().unwrap_or_default();
        let is_folder = mime_type == "application/vnd.google-apps.folder";

        let size_bytes = file
            .size
            .and_then(|s| s.parse::<i64>().ok())
            .unwrap_or(0);

        let modified_at = file
            .modified_time
            .as_deref()
            .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
            .map(|dt| dt.with_timezone(&Utc))
            .unwrap_or_else(Utc::now);

        let created_at = file
            .created_time
            .as_deref()
            .and_then(|t| DateTime::parse_from_rfc3339(t).ok())
            .map(|dt| dt.with_timezone(&Utc));

        let extension = std::path::Path::new(&file_name)
            .extension()
            .and_then(|ext| ext.to_str())
            .map(|s| s.to_string());

        Ok(FileEntry {
            path: file_id.to_string(),
            name: file_name,
            extension,
            size_bytes,
            modified_at,
            created_at,
            is_directory: is_folder,
            permissions: "read".to_string(),
            mime_type: Some(mime_type),
        })
    }
}
