use anyhow::{Context, Result};
use reqwest::Client;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use crate::config::WebDavConfig;

#[derive(Clone)]
pub struct WebDavClient {
    client: Client,
    config: Arc<WebDavConfig>,
}

impl WebDavClient {
    pub fn new(config: WebDavConfig) -> Result<Self> {
        let client = Client::builder()
            .timeout(std::time::Duration::from_secs(300))
            .build()
            .context("Failed to create HTTP client")?;

        Ok(Self {
            client,
            config: Arc::new(config),
        })
    }

    /// Get the full WebDAV URL for a user path
    fn get_url(&self, user: &str, path: &str) -> String {
        let base = self.config.url.trim_end_matches('/');
        let base_path = self.config.base_path.trim_matches('/');
        format!("{}/{}/{}/{}", base, base_path, user, path.trim_start_matches('/'))
    }

    /// Create a directory on WebDAV server
    pub async fn create_dir(&self, user: &str, path: &str) -> Result<()> {
        let url = self.get_url(user, path);
        tracing::info!("Creating directory on WebDAV: {}", url);

        let response = self
            .client
            .request(reqwest::Method::from_bytes(b"MKCOL")?, &url)
            .basic_auth(&self.config.username, Some(&self.config.password))
            .send()
            .await
            .context("Failed to create directory on WebDAV")?;

        if response.status().is_success() || response.status().as_u16() == 405 {
            // 405 means already exists
            Ok(())
        } else {
            anyhow::bail!(
                "Failed to create directory: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )
        }
    }

    /// Upload a file to WebDAV server
    pub async fn upload_file(&self, user: &str, remote_path: &str, data: Vec<u8>) -> Result<()> {
        let url = self.get_url(user, remote_path);
        tracing::info!("Uploading file to WebDAV: {} ({} bytes)", url, data.len());

        // Ensure parent directory exists
        if let Some(parent) = Path::new(remote_path).parent() {
            if let Some(parent_str) = parent.to_str() {
                if !parent_str.is_empty() {
                    self.create_dir(user, parent_str).await?;
                }
            }
        }

        let response = self
            .client
            .put(&url)
            .basic_auth(&self.config.username, Some(&self.config.password))
            .body(data)
            .send()
            .await
            .context("Failed to upload file to WebDAV")?;

        if response.status().is_success() {
            Ok(())
        } else {
            anyhow::bail!(
                "Failed to upload file: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )
        }
    }

    /// Download a file from WebDAV server
    pub async fn download_file(&self, user: &str, remote_path: &str) -> Result<Vec<u8>> {
        let url = self.get_url(user, remote_path);
        tracing::info!("Downloading file from WebDAV: {}", url);

        let response = self
            .client
            .get(&url)
            .basic_auth(&self.config.username, Some(&self.config.password))
            .send()
            .await
            .context("Failed to download file from WebDAV")?;

        if response.status().is_success() {
            let data = response
                .bytes()
                .await
                .context("Failed to read response body")?
                .to_vec();
            Ok(data)
        } else if response.status().as_u16() == 404 {
            Ok(Vec::new()) // File doesn't exist yet
        } else {
            anyhow::bail!(
                "Failed to download file: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )
        }
    }

    /// Delete a file from WebDAV server
    pub async fn delete_file(&self, user: &str, remote_path: &str) -> Result<()> {
        let url = self.get_url(user, remote_path);
        tracing::info!("Deleting file from WebDAV: {}", url);

        let response = self
            .client
            .delete(&url)
            .basic_auth(&self.config.username, Some(&self.config.password))
            .send()
            .await
            .context("Failed to delete file from WebDAV")?;

        if response.status().is_success() || response.status().as_u16() == 404 {
            Ok(())
        } else {
            anyhow::bail!(
                "Failed to delete file: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )
        }
    }

    /// List files in a directory on WebDAV server
    pub async fn list_files(&self, user: &str, path: &str) -> Result<Vec<String>> {
        let url = self.get_url(user, path);
        tracing::info!("Listing files on WebDAV: {}", url);

        let propfind_body = r#"<?xml version="1.0" encoding="utf-8" ?>
<D:propfind xmlns:D="DAV:">
    <D:prop>
        <D:displayname/>
    </D:prop>
</D:propfind>"#;

        let response = self
            .client
            .request(reqwest::Method::from_bytes(b"PROPFIND")?, &url)
            .basic_auth(&self.config.username, Some(&self.config.password))
            .header("Depth", "1")
            .body(propfind_body)
            .send()
            .await
            .context("Failed to list files on WebDAV")?;

        if response.status().is_success() {
            // Simple parsing - in production, use proper XML parsing
            let text = response.text().await?;
            let files: Vec<String> = text
                .split("<D:displayname>")
                .skip(1)
                .filter_map(|s| s.split("</D:displayname>").next())
                .map(|s| s.to_string())
                .collect();
            Ok(files)
        } else if response.status().as_u16() == 404 {
            Ok(Vec::new())
        } else {
            anyhow::bail!(
                "Failed to list files: {} - {}",
                response.status(),
                response.text().await.unwrap_or_default()
            )
        }
    }
}
