use crate::auth::{decrypt_credentials, encrypt_credentials, GoogleDriveCredentials};
use crate::db::google_accounts;
use crate::error::AppError;
use chrono::{TimeDelta, Utc};
use serde::{Deserialize, Serialize};
use sqlx::SqlitePool;
use tauri::State;

const GOOGLE_CLIENT_ID: &str = match option_env!("GOOGLE_CLIENT_ID") {
    Some(id) => id,
    None => "YOUR_CLIENT_ID",
};
const GOOGLE_CLIENT_SECRET: &str = match option_env!("GOOGLE_CLIENT_SECRET") {
    Some(secret) => secret,
    None => "YOUR_CLIENT_SECRET",
};

#[derive(Debug, Serialize)]
#[allow(dead_code)]
pub struct GoogleAccount {
    pub id: i64,
    pub email: String,
    pub created_at: String,
    pub updated_at: String,
}

#[tauri::command]
pub async fn start_google_oauth(pool: State<'_, SqlitePool>) -> Result<i64, AppError> {
    use std::sync::{Arc, Mutex};
    use std::time::Duration;

    let auth_url = format!(
        "https://accounts.google.com/o/oauth2/auth?\
        client_id={}&\
        redirect_uri=http://localhost:8080&\
        response_type=code&\
        scope=https://www.googleapis.com/auth/drive.readonly&\
        access_type=offline",
        GOOGLE_CLIENT_ID
    );

    let code_receiver = Arc::new(Mutex::new(None));
    let code_receiver_clone = Arc::clone(&code_receiver);

    let server = tiny_http::Server::http("127.0.0.1:8080")
        .map_err(|e| AppError::NetworkError(format!("Failed to start OAuth server: {}", e)))?;

    let server_handle = std::thread::spawn(move || {
        if let Ok(Some(request)) = server.recv_timeout(Duration::from_secs(120)) {
            let url = request.url();
            if let Some(code_start) = url.find("code=") {
                let code_str = &url[code_start + 5..];
                let code = if let Some(amp_pos) = code_str.find('&') {
                    &code_str[..amp_pos]
                } else {
                    code_str
                };

                *code_receiver_clone.lock().unwrap() = Some(code.to_string());

                let response = tiny_http::Response::from_string(
                    "<html><body><h1>Authorization successful!</h1><p>You can close this window now.</p></body></html>"
                ).with_header(
                    tiny_http::Header::from_bytes(&b"Content-Type"[..], &b"text/html"[..]).unwrap()
                );
                let _ = request.respond(response);
            }
        }
    });

    tokio::task::spawn_blocking(move || {
        let _ = open::that(&auth_url);
    }).await.ok();

    server_handle.join().ok();

    let code = code_receiver.lock().unwrap().clone()
        .ok_or_else(|| AppError::AuthError("OAuth timeout or authorization cancelled".to_string()))?;

    let account_id = exchange_code_for_token(&code, &pool).await?;

    Ok(account_id)
}

async fn exchange_code_for_token(code: &str, pool: &SqlitePool) -> Result<i64, AppError> {
    let client = reqwest::Client::new();

    let params = [
        ("code", code),
        ("client_id", GOOGLE_CLIENT_ID),
        ("client_secret", GOOGLE_CLIENT_SECRET),
        ("redirect_uri", "http://localhost:8080"),
        ("grant_type", "authorization_code"),
    ];

    let response = client
        .post("https://oauth2.googleapis.com/token")
        .form(&params)
        .send()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
        refresh_token: Option<String>,
        expires_in: Option<i64>,
        token_type: String,
    }

    let token: TokenResponse = response
        .json()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    let token_duration = TimeDelta::try_seconds((token.expires_in.unwrap_or(0) - 300).max(0)).unwrap_or_default();

    let now = Utc::now();

    let credentials = GoogleDriveCredentials {
        access_token: token.access_token.clone(),
        refresh_token: token.refresh_token,
        token_type: token.token_type,
        expires_at: now + token_duration,
    };

    let credentials_json = serde_json::to_string(&credentials)
        .map_err(|e| AppError::SerializationError(e.to_string()))?;

    let encrypted = encrypt_credentials(&credentials_json)
        .map_err(|e| AppError::EncryptionError(e.to_string()))?;

    let email = get_user_email(&token.access_token)
        .await
        .unwrap_or_else(|_| "unknown@email.com".to_string());

    let account_id = google_accounts::create_account(pool, &email, &encrypted).await?;

    Ok(account_id)
}

#[tauri::command]
pub async fn complete_google_oauth(
    code: String,
    pool: State<'_, SqlitePool>,
) -> Result<i64, AppError> {
    let client = reqwest::Client::new();

    let params = [
        ("code", code.as_str()),
        ("client_id", GOOGLE_CLIENT_ID),
        ("client_secret", GOOGLE_CLIENT_SECRET),
        ("redirect_uri", "http://localhost:8080"),
        ("grant_type", "authorization_code"),
    ];

    let response = client
        .post("https://oauth2.googleapis.com/token")
        .form(&params)
        .send()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
        refresh_token: Option<String>,
        expires_in: Option<i64>,
        token_type: String,
    }

    let token: TokenResponse = response
        .json()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    let token_duration = TimeDelta::try_seconds((token.expires_in.unwrap_or(0) - 300).max(0)).unwrap_or_default();
    let now = Utc::now();

    let credentials = GoogleDriveCredentials {
        access_token: token.access_token.clone(),
        refresh_token: token.refresh_token,
        token_type: token.token_type,
        expires_at: now + token_duration,
    };

    let credentials_json = serde_json::to_string(&credentials)
        .map_err(|e| AppError::SerializationError(e.to_string()))?;

    let encrypted = encrypt_credentials(&credentials_json)
        .map_err(|e| AppError::EncryptionError(e.to_string()))?;

    let email = get_user_email(&token.access_token)
        .await
        .unwrap_or_else(|_| "unknown@email.com".to_string());

    let account_id = google_accounts::create_account(&pool, &email, &encrypted).await?;

    Ok(account_id)
}

#[tauri::command]
pub async fn validate_google_credentials(
    account_id: i64,
    pool: State<'_, SqlitePool>,
) -> Result<bool, AppError> {
    let account = google_accounts::get_account(&pool, account_id).await?;

    let credentials_json = decrypt_credentials(&account.encrypted_credentials)
        .map_err(|e| AppError::DecryptionError(e.to_string()))?;

    let _credentials: GoogleDriveCredentials = serde_json::from_str(&credentials_json)
        .map_err(|e| AppError::SerializationError(e.to_string()))?;

    Ok(true)
}

#[tauri::command]
pub async fn upload_service_account(
    json_content: String,
    pool: State<'_, SqlitePool>,
) -> Result<i64, AppError> {
    let _service_account: serde_json::Value = serde_json::from_str(&json_content)
        .map_err(|e| AppError::SerializationError(format!("Invalid JSON: {}", e)))?;

    let encrypted = encrypt_credentials(&json_content)
        .map_err(|e| AppError::EncryptionError(e.to_string()))?;

    let email = _service_account
        .get("client_email")
        .and_then(|v| v.as_str())
        .unwrap_or("service-account@example.com")
        .to_string();

    let account_id = google_accounts::create_account(&pool, &email, &encrypted).await?;

    Ok(account_id)
}

#[tauri::command]
pub async fn list_google_accounts(
    pool: State<'_, SqlitePool>,
) -> Result<Vec<GoogleAccount>, AppError> {
    let accounts = google_accounts::list_accounts(&pool).await?;

    Ok(accounts
        .into_iter()
        .map(|acc| GoogleAccount {
            id: acc.id,
            email: acc.email,
            created_at: acc.created_at,
            updated_at: acc.updated_at,
        })
        .collect())
}

#[tauri::command]
pub async fn delete_google_account(
    account_id: i64,
    pool: State<'_, SqlitePool>,
) -> Result<(), AppError> {
    google_accounts::delete_account(&pool, account_id).await?;
    Ok(())
}

async fn get_user_email(access_token: &str) -> Result<String, AppError> {
    let client = reqwest::Client::new();
    let response = client
        .get("https://www.googleapis.com/oauth2/v2/userinfo")
        .bearer_auth(access_token)
        .send()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    #[derive(Deserialize)]
    struct UserInfo {
        email: String,
    }

    let user_info: UserInfo = response
        .json()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    Ok(user_info.email)
}
