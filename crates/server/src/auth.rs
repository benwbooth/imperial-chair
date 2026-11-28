use crate::storage;
use axum::http::HeaderMap;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::sync::RwLock;
use tracing::{info, warn};
use uuid::Uuid;

pub const SESSION_COOKIE_NAME: &str = "imperial_session";
pub const SESSION_TTL_SECS: u64 = 30 * 24 * 3600; // 30 days
const HASH_ROUNDS: usize = 100_000;

#[derive(Debug, Clone, Serialize, Deserialize)]
struct StoredCredentials {
    username: String,
    salt: String,
    password_hash: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct SessionRecord {
    username: String,
    expires_at: u64,
}

pub struct AuthManager {
    credentials: RwLock<Option<StoredCredentials>>,
    sessions: RwLock<HashMap<String, SessionRecord>>,
}

impl AuthManager {
    pub fn new(default_username: String, default_password: Option<String>) -> Self {
        let creds = match default_password
            .map(|p| p.trim_end_matches(&['\r', '\n'][..]).to_string())
            .filter(|p| !p.is_empty())
        {
            None => None,
            Some(pass) => {
                if let Some(existing) = load_credentials() {
                    Some(existing)
                } else {
                    let user = default_username.trim();
                    let user = if user.is_empty() { "admin" } else { user };
                    let salt = random_hex_128();
                    let password_hash = hash_password(&salt, &pass);
                    let initial = StoredCredentials {
                        username: user.to_string(),
                        salt,
                        password_hash,
                    };
                    persist_credentials(&initial);
                    Some(initial)
                }
            }
        };

        let initial_sessions = if creds.is_some() {
            load_sessions()
        } else {
            HashMap::new()
        };

        Self {
            credentials: RwLock::new(creds),
            sessions: RwLock::new(initial_sessions),
        }
    }

    pub async fn is_enabled(&self) -> bool {
        self.credentials.read().await.is_some()
    }

    pub async fn configured_username(&self) -> Option<String> {
        self.credentials.read().await.as_ref().map(|c| c.username.clone())
    }

    pub async fn verify_credentials(&self, username: &str, password: &str) -> Option<String> {
        let guard = self.credentials.read().await;
        let creds = guard.as_ref()?;
        let user_ok = ct_eq(username.trim().as_bytes(), creds.username.as_bytes());
        let computed = hash_password(&creds.salt, password);
        let pass_ok = ct_eq(computed.as_bytes(), creds.password_hash.as_bytes());
        if user_ok && pass_ok {
            Some(creds.username.clone())
        } else {
            None
        }
    }

    pub async fn update_credentials(
        &self,
        headers: &HeaderMap,
        current_password: &str,
        new_username: &str,
        new_password: Option<&str>,
    ) -> Result<String, String> {
        let trimmed_user = new_username.trim();
        if trimmed_user.is_empty() || trimmed_user.len() > 64 {
            return Err("Username must be between 1 and 64 characters.".into());
        }
        let next_pass = new_password.filter(|p| !p.is_empty());
        if let Some(p) = next_pass {
            if p.len() < 4 {
                return Err("New password must be at least 4 characters.".into());
            }
        }

        let updated = {
            let mut guard = self.credentials.write().await;
            let Some(creds) = guard.as_mut() else {
                return Err("Authentication is disabled on this server.".into());
            };
            let computed = hash_password(&creds.salt, current_password);
            if !ct_eq(computed.as_bytes(), creds.password_hash.as_bytes()) {
                return Err("Current password is incorrect.".into());
            }

            creds.username = trimmed_user.to_string();
            if let Some(new_pw) = next_pass {
                let new_salt = random_hex_128();
                creds.password_hash = hash_password(&new_salt, new_pw);
                creds.salt = new_salt;
            }
            creds.clone()
        };

        persist_credentials(&updated);

        // Keep only the caller's current session active (with updated username); revoke all other devices.
        let caller_token = extract_cookie(headers, SESSION_COOKIE_NAME);
        let now = now_unix();
        let snapshot = {
            let mut map = self.sessions.write().await;
            if let Some(tok) = caller_token {
                let kept = map.remove(&tok).filter(|r| r.expires_at > now);
                map.clear();
                if let Some(mut rec) = kept {
                    rec.username = updated.username.clone();
                    map.insert(tok, rec);
                }
            } else {
                map.clear();
            }
            map.clone()
        };
        persist_sessions(&snapshot);

        info!("Updated login credentials (username='{}')", updated.username);
        Ok(updated.username)
    }

    pub async fn create_session(&self, username: String) -> String {
        let token = format!("{}{}", random_hex_128(), random_hex_128());
        let now = now_unix();
        let record = SessionRecord {
            username,
            expires_at: now.saturating_add(SESSION_TTL_SECS),
        };
        let snapshot = {
            let mut map = self.sessions.write().await;
            map.retain(|_, v| v.expires_at > now);
            map.insert(token.clone(), record);
            map.clone()
        };
        persist_sessions(&snapshot);
        token
    }

    pub async fn validate_headers(&self, headers: &HeaderMap) -> Option<String> {
        if !self.is_enabled().await {
            return Some("local".into());
        }
        let token = extract_cookie(headers, SESSION_COOKIE_NAME)?;
        self.validate_token(&token).await
    }

    pub async fn validate_token(&self, token: &str) -> Option<String> {
        if !self.is_enabled().await {
            return Some("local".into());
        }
        let now = now_unix();
        let map = self.sessions.read().await;
        map.get(token)
            .filter(|rec| rec.expires_at > now)
            .map(|rec| rec.username.clone())
    }

    pub async fn revoke_headers(&self, headers: &HeaderMap) {
        if let Some(token) = extract_cookie(headers, SESSION_COOKIE_NAME) {
            self.revoke_token(&token).await;
        }
    }

    pub async fn revoke_token(&self, token: &str) {
        let now = now_unix();
        let snapshot = {
            let mut map = self.sessions.write().await;
            map.remove(token);
            map.retain(|_, v| v.expires_at > now);
            map.clone()
        };
        persist_sessions(&snapshot);
    }
}

pub fn build_session_cookie(token: &str, max_age: u64, secure: bool) -> String {
    let mut c = format!(
        "{SESSION_COOKIE_NAME}={token}; HttpOnly; SameSite=Lax; Path=/; Max-Age={max_age}"
    );
    if secure {
        c.push_str("; Secure");
    }
    c
}

pub fn is_https_request(headers: &HeaderMap) -> bool {
    headers
        .get("x-forwarded-proto")
        .and_then(|v| v.to_str().ok())
        .map(|s| s.eq_ignore_ascii_case("https"))
        .unwrap_or(false)
}

pub fn extract_cookie(headers: &HeaderMap, name: &str) -> Option<String> {
    for val in headers.get_all(axum::http::header::COOKIE) {
        if let Ok(raw) = val.to_str() {
            for part in raw.split(';') {
                let part = part.trim();
                if let Some((k, v)) = part.split_once('=') {
                    if k.trim() == name {
                        let v = v.trim();
                        if !v.is_empty() {
                            return Some(v.to_string());
                        }
                    }
                }
            }
        }
    }
    None
}

fn random_hex_128() -> String {
    format!("{:032x}", Uuid::new_v4().as_u128())
}

fn hash_password(salt: &str, password: &str) -> String {
    let salt_bytes = salt.as_bytes();
    let mut h = Sha256::new();
    h.update(salt_bytes);
    h.update(b":");
    h.update(password.as_bytes());
    let mut digest = h.finalize();

    for _ in 1..HASH_ROUNDS {
        let mut h = Sha256::new();
        h.update(digest);
        h.update(salt_bytes);
        digest = h.finalize();
    }

    let mut hex = String::with_capacity(64);
    for b in digest {
        use std::fmt::Write;
        let _ = write!(&mut hex, "{b:02x}");
    }
    hex
}

fn ct_eq(a: &[u8], b: &[u8]) -> bool {
    let len_diff = a.len() ^ b.len();
    let max_len = a.len().max(b.len());
    let mut diff = len_diff;
    for i in 0..max_len {
        let ba = a.get(i).copied().unwrap_or(0);
        let bb = b.get(i).copied().unwrap_or(0);
        diff |= (ba ^ bb) as usize;
    }
    diff == 0
}

fn now_unix() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0)
}

fn load_credentials() -> Option<StoredCredentials> {
    let path = storage::auth_file_path();
    if !path.exists() {
        return None;
    }
    match std::fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<StoredCredentials>(&text) {
            Ok(creds) if !creds.username.is_empty() && !creds.password_hash.is_empty() => {
                Some(creds)
            }
            Ok(_) => None,
            Err(e) => {
                warn!("Failed to parse {}: {e}", path.display());
                None
            }
        },
        Err(e) => {
            warn!("Failed to read {}: {e}", path.display());
            None
        }
    }
}

fn persist_credentials(creds: &StoredCredentials) {
    let path = storage::auth_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(creds) {
        Ok(json) => {
            if let Err(e) = std::fs::write(&path, json) {
                warn!("Failed to persist {}: {e}", path.display());
                return;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
            }
        }
        Err(e) => warn!("Failed to serialize auth credentials: {e}"),
    }
}

fn load_sessions() -> HashMap<String, SessionRecord> {
    let path = storage::sessions_file_path();
    if !path.exists() {
        return HashMap::new();
    }
    let now = now_unix();
    match std::fs::read_to_string(&path) {
        Ok(text) => match serde_json::from_str::<HashMap<String, SessionRecord>>(&text) {
            Ok(mut map) => {
                map.retain(|_, v| v.expires_at > now);
                map
            }
            Err(e) => {
                warn!("Failed to parse {}: {e}", path.display());
                HashMap::new()
            }
        },
        Err(e) => {
            warn!("Failed to read {}: {e}", path.display());
            HashMap::new()
        }
    }
}

fn persist_sessions(map: &HashMap<String, SessionRecord>) {
    let path = storage::sessions_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    match serde_json::to_string_pretty(map) {
        Ok(json) => {
            if let Err(e) = std::fs::write(&path, json) {
                warn!("Failed to persist {}: {e}", path.display());
                return;
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                let _ = std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o600));
            }
        }
        Err(e) => warn!("Failed to serialize sessions: {e}"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use axum::http::HeaderValue;

    #[test]
    fn constant_time_eq_works() {
        assert!(ct_eq(b"secret123", b"secret123"));
        assert!(!ct_eq(b"secret123", b"secret124"));
        assert!(!ct_eq(b"secret123", b"secret12"));
        assert!(!ct_eq(b"", b"a"));
        assert!(ct_eq(b"", b""));
    }

    #[test]
    fn extracts_session_cookie() {
        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::COOKIE,
            HeaderValue::from_static("foo=bar; imperial_session=abc123; theme=dark"),
        );
        assert_eq!(
            extract_cookie(&headers, SESSION_COOKIE_NAME).as_deref(),
            Some("abc123")
        );
        assert_eq!(extract_cookie(&headers, "missing"), None);
    }

    #[tokio::test]
    async fn session_and_credential_update_lifecycle() {
        let dir = std::env::temp_dir().join(format!("imperial-auth-test-{}", Uuid::new_v4()));
        storage::init_data_dir(Some(dir.clone()));

        let mgr = AuthManager::new("admin".into(), Some("admin".into()));
        assert!(mgr.is_enabled().await);
        assert_eq!(
            mgr.verify_credentials("admin", "admin").await.as_deref(),
            Some("admin")
        );
        assert_eq!(mgr.verify_credentials("admin", "wrong").await, None);

        let token1 = mgr.create_session("admin".into()).await;
        let token2 = mgr.create_session("admin".into()).await;
        assert_eq!(token1.len(), 64);

        let mut headers = HeaderMap::new();
        headers.insert(
            axum::http::header::COOKIE,
            HeaderValue::from_str(&format!("{SESSION_COOKIE_NAME}={token1}")).unwrap(),
        );

        // Wrong current password rejected
        assert!(mgr
            .update_credentials(&headers, "nope", "ben", Some("newpass"))
            .await
            .is_err());

        // Valid credential update succeeds, keeps token1, revokes token2
        let new_user = mgr
            .update_credentials(&headers, "admin", "ben", Some("newpass"))
            .await
            .unwrap();
        assert_eq!(new_user, "ben");
        assert_eq!(mgr.verify_credentials("admin", "admin").await, None);
        assert_eq!(
            mgr.verify_credentials("ben", "newpass").await.as_deref(),
            Some("ben")
        );
        assert_eq!(mgr.validate_token(&token1).await.as_deref(), Some("ben"));
        assert_eq!(mgr.validate_token(&token2).await, None);

        let _ = std::fs::remove_dir_all(dir);
    }
}
