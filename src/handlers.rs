use axum::{
    body::Bytes,
    extract::{Path, Query, State},
    http::{header, HeaderMap, StatusCode},
    response::{IntoResponse, Response},
    Json,
};
use serde::{Deserialize, Serialize};
use std::sync::Arc;

use crate::{
    auth::{extract_auth_token, generate_hkey, verify_credentials},
    config::Config,
    sync::SyncManager,
};

pub type AppState = Arc<ServerState>;

pub struct ServerState {
    pub config: Config,
    pub sync_manager: SyncManager,
}

// Request/Response types based on Anki protocol

#[derive(Debug, Deserialize, Serialize)]
pub struct HostKeyRequest {
    #[serde(rename = "u")]
    pub username: String,
    #[serde(rename = "p")]
    pub password: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct HostKeyResponse {
    pub key: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MetaRequest {
    #[serde(rename = "v")]
    pub version: i32,
    #[serde(rename = "cv")]
    pub client_version: String,
}

#[derive(Debug, Deserialize, Serialize)]
pub struct MetaResponse {
    #[serde(rename = "scm")]
    pub server_schema_version: i64,
    #[serde(rename = "ts")]
    pub server_timestamp: i64,
    #[serde(rename = "mod")]
    pub server_modified: i64,
    #[serde(rename = "usn")]
    pub server_usn: i32,
    #[serde(rename = "msg")]
    pub message: String,
    #[serde(rename = "cont")]
    pub should_continue: bool,
}

#[derive(Debug, Deserialize)]
pub struct MediaBeginQuery {
    pub k: String, // host key
    pub v: String, // client version
}

#[derive(Debug, Serialize)]
pub struct MediaBeginResponse {
    pub data: Vec<MediaFileInfo>,
    pub err: String,
}

#[derive(Debug, Serialize)]
pub struct MediaFileInfo {
    pub fname: String,
    pub size: i64,
    pub sha256: String,
}

/// Health check endpoint
pub async fn health_check() -> impl IntoResponse {
    (StatusCode::OK, "OK")
}

/// Host key authentication endpoint
pub async fn host_key(
    State(state): State<AppState>,
    Json(req): Json<HostKeyRequest>,
) -> Result<Json<HostKeyResponse>, AppError> {
    tracing::info!("Host key request for user: {}", req.username);

    let hkey = verify_credentials(&state.config.users, &req.username, &req.password)
        .ok_or_else(|| AppError::Unauthorized("Invalid credentials".to_string()))?;

    // Initialize session
    state
        .sync_manager
        .get_session(&req.username, &hkey)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok(Json(HostKeyResponse { key: hkey }))
}

/// Meta endpoint - returns server state
pub async fn meta(
    State(state): State<AppState>,
    headers: HeaderMap,
    Json(req): Json<MetaRequest>,
) -> Result<Json<MetaResponse>, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Meta request, version: {}, client: {}", req.version, req.client_version);

    // Return basic metadata
    let now = chrono::Utc::now().timestamp();
    Ok(Json(MetaResponse {
        server_schema_version: 11,
        server_timestamp: now,
        server_modified: now,
        server_usn: 0,
        message: String::new(),
        should_continue: true,
    }))
}

/// Start sync endpoint
pub async fn start_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Start sync request");

    // Return empty response to indicate sync can proceed
    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Apply graves (deletions) endpoint
pub async fn apply_graves(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Apply graves request");

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Apply changes endpoint
pub async fn apply_changes(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Apply changes request ({} bytes)", body.len());

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Chunk retrieval endpoint
pub async fn chunk(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Chunk request");

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Apply chunk endpoint
pub async fn apply_chunk(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Apply chunk request ({} bytes)", body.len());

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Sanity check endpoint
pub async fn sanity_check(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Sanity check request");

    Ok((StatusCode::OK, "OK").into_response())
}

/// Finish sync endpoint
pub async fn finish_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Finish sync request");

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Abort sync endpoint
pub async fn abort_sync(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Abort sync request");

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Upload full collection endpoint
pub async fn upload_collection(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Upload collection request ({} bytes)", body.len());

    state
        .sync_manager
        .upload_collection(&hkey, body.to_vec())
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Download full collection endpoint
pub async fn download_collection(
    State(state): State<AppState>,
    headers: HeaderMap,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Download collection request");

    let data = state
        .sync_manager
        .download_collection(&hkey)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::OK, data).into_response())
}

/// Media sync begin endpoint
pub async fn media_begin(
    State(state): State<AppState>,
    Query(params): Query<MediaBeginQuery>,
) -> Result<Json<MediaBeginResponse>, AppError> {
    tracing::info!("Media begin request");

    let files = state
        .sync_manager
        .list_media(&params.k)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    let file_info: Vec<MediaFileInfo> = files
        .into_iter()
        .map(|fname| MediaFileInfo {
            fname,
            size: 0,
            sha256: String::new(),
        })
        .collect();

    Ok(Json(MediaBeginResponse {
        data: file_info,
        err: String::new(),
    }))
}

/// Media changes endpoint
pub async fn media_changes(
    State(state): State<AppState>,
    headers: HeaderMap,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Media changes request");

    Ok((StatusCode::OK, Vec::<u8>::new()).into_response())
}

/// Media upload endpoint
pub async fn media_upload(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
    body: Bytes,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Media upload request: {}", filename);

    state
        .sync_manager
        .upload_media(&hkey, &filename, body.to_vec())
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::OK, "OK").into_response())
}

/// Media download endpoint
pub async fn media_download(
    State(state): State<AppState>,
    headers: HeaderMap,
    Path(filename): Path<String>,
) -> Result<Response, AppError> {
    let hkey = extract_hkey(&headers)?;
    tracing::info!("Media download request: {}", filename);

    let data = state
        .sync_manager
        .download_media(&hkey, &filename)
        .await
        .map_err(|e| AppError::Internal(e.to_string()))?;

    Ok((StatusCode::OK, data).into_response())
}

/// Extract hkey from headers
fn extract_hkey(headers: &HeaderMap) -> Result<String, AppError> {
    let auth = headers
        .get(header::AUTHORIZATION)
        .and_then(|v| v.to_str().ok())
        .ok_or_else(|| AppError::Unauthorized("Missing authorization header".to_string()))?;

    extract_auth_token(auth)
        .or_else(|| {
            // Try to extract from raw header
            Some(auth.to_string())
        })
        .ok_or_else(|| AppError::Unauthorized("Invalid authorization header".to_string()))
}

// Error handling

#[derive(Debug)]
pub enum AppError {
    Unauthorized(String),
    Internal(String),
}

impl IntoResponse for AppError {
    fn into_response(self) -> Response {
        let (status, message) = match self {
            AppError::Unauthorized(msg) => (StatusCode::UNAUTHORIZED, msg),
            AppError::Internal(msg) => (StatusCode::INTERNAL_SERVER_ERROR, msg),
        };

        (status, message).into_response()
    }
}
