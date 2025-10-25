use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use tokio::sync::RwLock;

use crate::webdav::WebDavClient;

/// Manages user sessions and sync state
#[derive(Clone)]
pub struct SyncManager {
    users: Arc<RwLock<HashMap<String, UserSession>>>,
    webdav: Arc<WebDavClient>,
    storage_path: PathBuf,
}

pub struct UserSession {
    pub username: String,
    pub hkey: String,
    pub collection_path: PathBuf,
    pub media_path: PathBuf,
    pub sync_state: SyncState,
}

#[derive(Debug, Clone, Default)]
pub struct SyncState {
    pub collection_modified: bool,
    pub media_modified: bool,
    pub last_sync: Option<i64>,
}

impl SyncManager {
    pub fn new(storage_path: PathBuf, webdav: WebDavClient) -> Self {
        Self {
            users: Arc::new(RwLock::new(HashMap::new())),
            webdav: Arc::new(webdav),
            storage_path,
        }
    }

    /// Get or create a user session
    pub async fn get_session(&self, username: &str, hkey: &str) -> Result<()> {
        let mut users = self.users.write().await;

        if !users.contains_key(hkey) {
            let user_dir = self.storage_path.join(username);
            tokio::fs::create_dir_all(&user_dir)
                .await
                .context("Failed to create user directory")?;

            let collection_path = user_dir.join("collection.anki2");
            let media_path = user_dir.join("media");

            tokio::fs::create_dir_all(&media_path)
                .await
                .context("Failed to create media directory")?;

            // Initialize WebDAV directories
            self.webdav.create_dir(username, "").await?;
            self.webdav.create_dir(username, "media").await?;

            let session = UserSession {
                username: username.to_string(),
                hkey: hkey.to_string(),
                collection_path,
                media_path,
                sync_state: SyncState::default(),
            };

            users.insert(hkey.to_string(), session);
        }

        Ok(())
    }

    /// Upload collection to WebDAV
    pub async fn upload_collection(&self, hkey: &str, data: Vec<u8>) -> Result<()> {
        let users = self.users.read().await;
        let session = users
            .get(hkey)
            .context("Session not found")?;

        // Save locally
        tokio::fs::write(&session.collection_path, &data)
            .await
            .context("Failed to write collection file")?;

        // Upload to WebDAV
        self.webdav
            .upload_file(&session.username, "collection.anki2", data)
            .await?;

        tracing::info!("Collection uploaded for user: {}", session.username);
        Ok(())
    }

    /// Download collection from WebDAV
    pub async fn download_collection(&self, hkey: &str) -> Result<Vec<u8>> {
        let users = self.users.read().await;
        let session = users
            .get(hkey)
            .context("Session not found")?;

        // Try to download from WebDAV first
        let data = self.webdav
            .download_file(&session.username, "collection.anki2")
            .await?;

        if !data.is_empty() {
            // Save locally
            tokio::fs::write(&session.collection_path, &data)
                .await
                .context("Failed to write collection file")?;
            Ok(data)
        } else if session.collection_path.exists() {
            // Fallback to local file
            let data = tokio::fs::read(&session.collection_path)
                .await
                .context("Failed to read collection file")?;
            Ok(data)
        } else {
            Ok(Vec::new())
        }
    }

    /// Upload media file to WebDAV
    pub async fn upload_media(&self, hkey: &str, filename: &str, data: Vec<u8>) -> Result<()> {
        let users = self.users.read().await;
        let session = users
            .get(hkey)
            .context("Session not found")?;

        // Save locally
        let local_path = session.media_path.join(filename);
        tokio::fs::write(&local_path, &data)
            .await
            .context("Failed to write media file")?;

        // Upload to WebDAV
        let remote_path = format!("media/{}", filename);
        self.webdav
            .upload_file(&session.username, &remote_path, data)
            .await?;

        tracing::info!("Media file uploaded: {} for user: {}", filename, session.username);
        Ok(())
    }

    /// Download media file from WebDAV
    pub async fn download_media(&self, hkey: &str, filename: &str) -> Result<Vec<u8>> {
        let users = self.users.read().await;
        let session = users
            .get(hkey)
            .context("Session not found")?;

        let remote_path = format!("media/{}", filename);

        // Try to download from WebDAV first
        let data = self.webdav
            .download_file(&session.username, &remote_path)
            .await?;

        if !data.is_empty() {
            // Save locally
            let local_path = session.media_path.join(filename);
            tokio::fs::write(&local_path, &data)
                .await
                .context("Failed to write media file")?;
            Ok(data)
        } else {
            // Fallback to local file
            let local_path = session.media_path.join(filename);
            if local_path.exists() {
                let data = tokio::fs::read(&local_path)
                    .await
                    .context("Failed to read media file")?;
                Ok(data)
            } else {
                Ok(Vec::new())
            }
        }
    }

    /// List media files
    pub async fn list_media(&self, hkey: &str) -> Result<Vec<String>> {
        let users = self.users.read().await;
        let session = users
            .get(hkey)
            .context("Session not found")?;

        self.webdav
            .list_files(&session.username, "media")
            .await
    }

    /// Delete media file
    pub async fn delete_media(&self, hkey: &str, filename: &str) -> Result<()> {
        let users = self.users.read().await;
        let session = users
            .get(hkey)
            .context("Session not found")?;

        // Delete locally
        let local_path = session.media_path.join(filename);
        if local_path.exists() {
            tokio::fs::remove_file(&local_path)
                .await
                .context("Failed to delete local media file")?;
        }

        // Delete from WebDAV
        let remote_path = format!("media/{}", filename);
        self.webdav
            .delete_file(&session.username, &remote_path)
            .await?;

        tracing::info!("Media file deleted: {} for user: {}", filename, session.username);
        Ok(())
    }
}
