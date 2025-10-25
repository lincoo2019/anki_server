use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Config {
    /// Server bind address
    #[serde(default = "default_host")]
    pub host: String,

    /// Server port
    #[serde(default = "default_port")]
    pub port: u16,

    /// Local storage path for temporary files
    #[serde(default = "default_storage_path")]
    pub storage_path: PathBuf,

    /// WebDAV configuration
    pub webdav: WebDavConfig,

    /// User authentication
    pub users: Vec<UserConfig>,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct WebDavConfig {
    /// WebDAV server URL
    pub url: String,

    /// WebDAV username
    pub username: String,

    /// WebDAV password
    pub password: String,

    /// Base path on WebDAV server
    #[serde(default = "default_webdav_base_path")]
    pub base_path: String,
}

#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct UserConfig {
    /// Username
    pub username: String,

    /// Password (plain text or hashed)
    pub password: String,
}

fn default_host() -> String {
    "0.0.0.0".to_string()
}

fn default_port() -> u16 {
    27701
}

fn default_storage_path() -> PathBuf {
    PathBuf::from("./data")
}

fn default_webdav_base_path() -> String {
    "/anki".to_string()
}

impl Config {
    /// Load configuration from TOML file
    pub fn from_file(path: &str) -> Result<Self> {
        let content = std::fs::read_to_string(path)?;
        let config: Config = toml::from_str(&content)?;
        Ok(config)
    }

    /// Load configuration from environment or use default
    pub fn from_env() -> Result<Self> {
        if let Ok(config_path) = std::env::var("CONFIG_PATH") {
            Self::from_file(&config_path)
        } else {
            Self::default_config()
        }
    }

    /// Create a default configuration
    fn default_config() -> Result<Self> {
        Ok(Config {
            host: default_host(),
            port: default_port(),
            storage_path: default_storage_path(),
            webdav: WebDavConfig {
                url: std::env::var("WEBDAV_URL")
                    .unwrap_or_else(|_| "http://localhost:8080/webdav".to_string()),
                username: std::env::var("WEBDAV_USER").unwrap_or_else(|_| "admin".to_string()),
                password: std::env::var("WEBDAV_PASS").unwrap_or_else(|_| "password".to_string()),
                base_path: default_webdav_base_path(),
            },
            users: vec![UserConfig {
                username: std::env::var("SYNC_USER")
                    .unwrap_or_else(|_| "ankiuser".to_string()),
                password: std::env::var("SYNC_PASS")
                    .unwrap_or_else(|_| "ankipass".to_string()),
            }],
        })
    }
}
