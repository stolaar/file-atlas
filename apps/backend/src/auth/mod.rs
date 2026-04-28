use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Nonce,
};
use argon2::{
    password_hash::{PasswordHasher, SaltString},
    Argon2,
};
use base64::{engine::general_purpose, Engine as _};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::{fs};

use crate::error::AppError;

const GOOGLE_CLIENT_ID: &str = match option_env!("GOOGLE_CLIENT_ID") {
    Some(id) => id,
    None => "YOUR_CLIENT_ID",
};
const GOOGLE_CLIENT_SECRET: &str = match option_env!("GOOGLE_CLIENT_SECRET") {
    Some(secret) => secret,
    None => "YOUR_CLIENT_SECRET",
};


#[derive(Debug, Serialize, Deserialize)]
pub struct GoogleDriveCredentials {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub token_type: String,
    pub expires_at: DateTime<Utc>,
}

fn get_encryption_key() -> Result<Vec<u8>, anyhow::Error> {
    let machine_id = get_machine_id()?;
    let app_secret = "file-atlas-secret-v1";
    let combined = format!("{}{}", machine_id, app_secret);

    let salt = SaltString::from_b64("ZmlsZWF0bGFzc2FsdA").unwrap();
    let argon2 = Argon2::default();

    let hash = argon2
        .hash_password(combined.as_bytes(), &salt)
        .map_err(|e| anyhow::anyhow!("Failed to derive key: {}", e))?;

    let hash_bytes = hash.hash.ok_or_else(|| anyhow::anyhow!("No hash generated"))?;
    Ok(hash_bytes.as_bytes()[..32].to_vec())
}

fn get_machine_id() -> Result<String, anyhow::Error> {
    #[cfg(target_os = "linux")]
    {
        if let Ok(id) = fs::read_to_string("/etc/machine-id") {
            return Ok(id.trim().to_string());
        }
        if let Ok(id) = fs::read_to_string("/var/lib/dbus/machine-id") {
            return Ok(id.trim().to_string());
        }
    }

    #[cfg(target_os = "macos")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("ioreg")
            .args(&["-rd1", "-c", "IOPlatformExpertDevice"])
            .output()
        {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                for line in stdout.lines() {
                    if line.contains("IOPlatformUUID") {
                        if let Some(uuid) = line.split('"').nth(3) {
                            return Ok(uuid.to_string());
                        }
                    }
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        use std::process::Command;
        if let Ok(output) = Command::new("wmic")
            .args(&["csproduct", "get", "UUID"])
            .output()
        {
            if let Ok(stdout) = String::from_utf8(output.stdout) {
                if let Some(uuid) = stdout.lines().nth(1) {
                    return Ok(uuid.trim().to_string());
                }
            }
        }
    }

    Err(anyhow::anyhow!("Unable to determine machine ID"))
}

pub fn encrypt_credentials(credentials_json: &str) -> Result<String, anyhow::Error> {
    let key = get_encryption_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| anyhow::anyhow!("Failed to create cipher: {}", e))?;

    let nonce_bytes: [u8; 12] = rand::random();
    let nonce = Nonce::from_slice(&nonce_bytes);

    let ciphertext = cipher
        .encrypt(nonce, credentials_json.as_bytes())
        .map_err(|e| anyhow::anyhow!("Encryption failed: {}", e))?;

    let mut result = nonce_bytes.to_vec();
    result.extend_from_slice(&ciphertext);

    Ok(general_purpose::STANDARD.encode(result))
}

pub fn decrypt_credentials(encrypted: &str) -> Result<String, anyhow::Error> {
    let key = get_encryption_key()?;
    let cipher = Aes256Gcm::new_from_slice(&key)
        .map_err(|e| anyhow::anyhow!("Failed to create cipher: {}", e))?;

    let decoded = general_purpose::STANDARD
        .decode(encrypted)
        .map_err(|e| anyhow::anyhow!("Base64 decode failed: {}", e))?;

    if decoded.len() < 12 {
        return Err(anyhow::anyhow!("Invalid encrypted data"));
    }

    let (nonce_bytes, ciphertext) = decoded.split_at(12);
    let nonce = Nonce::from_slice(nonce_bytes);

    let plaintext = cipher
        .decrypt(nonce, ciphertext)
        .map_err(|e| anyhow::anyhow!("Decryption failed: {}", e))?;

    String::from_utf8(plaintext).map_err(|e| anyhow::anyhow!("UTF-8 decode failed: {}", e))
}

pub async fn refresh_access_token(token: &str) -> crate::error::Result<String> {
    let client = reqwest::Client::new();
    let params = [("client_id", GOOGLE_CLIENT_ID), ("client_secret", GOOGLE_CLIENT_SECRET), ("refresh_token", token), ("grant_type", "refresh_token")];

    #[derive(Deserialize)]
    struct TokenResponse {
        access_token: String,
    }

    let response = client
        .post("https://oauth2.googleapis.com/token")
        .header("Content-Type", "application/x-www-form-urlencoded")
        .form(&params)
        .send()
        .await
        .map_err(|e| AppError::NetworkError(e.to_string()))?;

    let token: TokenResponse = response.json().await.map_err(|e| AppError::NetworkError(e.to_string()))?;

    return Ok(token.access_token);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_encryption_decryption() {
        let original = r#"{"access_token":"test_token","refresh_token":"test_refresh","token_type":"Bearer","expires_in":3600}"#;

        let encrypted = encrypt_credentials(original).unwrap();
        let decrypted = decrypt_credentials(&encrypted).unwrap();

        assert_eq!(original, decrypted);
    }
}
