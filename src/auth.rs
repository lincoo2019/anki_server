use crate::config::UserConfig;
use sha1::{Digest, Sha1};

/// Generate hkey from username:password
pub fn generate_hkey(username: &str, password: &str) -> String {
    let input = format!("{}:{}", username, password);
    let mut hasher = Sha1::new();
    hasher.update(input.as_bytes());
    hex::encode(hasher.finalize())
}

/// Verify user credentials
pub fn verify_credentials(users: &[UserConfig], username: &str, password: &str) -> Option<String> {
    users.iter().find(|u| u.username == username && u.password == password).map(|_| generate_hkey(username, password))
}

/// Extract authentication token from header
pub fn extract_auth_token(auth_header: &str) -> Option<String> {
    if auth_header.starts_with("Bearer ") {
        Some(auth_header[7..].to_string())
    } else {
        None
    }
}
