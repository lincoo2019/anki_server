mod auth;
mod config;
mod handlers;
mod sync;
mod webdav;

use anyhow::Result;
use axum::{
    routing::{get, post},
    Router,
};
use std::sync::Arc;
use tower_http::trace::TraceLayer;
use tracing_subscriber::{layer::SubscriberExt, util::SubscriberInitExt};

use config::Config;
use handlers::{AppState, ServerState};
use sync::SyncManager;
use webdav::WebDavClient;

#[tokio::main]
async fn main() -> Result<()> {
    // Initialize tracing
    tracing_subscriber::registry()
        .with(
            tracing_subscriber::EnvFilter::try_from_default_env()
                .unwrap_or_else(|_| "anki_webdav_sync=info,tower_http=debug".into()),
        )
        .with(tracing_subscriber::fmt::layer())
        .init();

    // Load configuration
    let config = Config::from_env()?;
    tracing::info!("Starting Anki WebDAV Sync Server");
    tracing::info!("Server: {}:{}", config.host, config.port);
    tracing::info!("WebDAV URL: {}", config.webdav.url);
    tracing::info!("Storage path: {:?}", config.storage_path);

    // Create storage directory
    tokio::fs::create_dir_all(&config.storage_path).await?;

    // Initialize WebDAV client
    let webdav = WebDavClient::new(config.webdav.clone())?;

    // Initialize sync manager
    let sync_manager = SyncManager::new(config.storage_path.clone(), webdav);

    // Create shared state
    let state = Arc::new(ServerState {
        config: config.clone(),
        sync_manager,
    });

    // Build router
    let app = Router::new()
        // Health check
        .route("/health", get(handlers::health_check))
        // Authentication
        .route("/hostkey", post(handlers::host_key))
        // Collection sync endpoints
        .route("/sync/meta", post(handlers::meta))
        .route("/sync/start", post(handlers::start_sync))
        .route("/sync/applyGraves", post(handlers::apply_graves))
        .route("/sync/applyChanges", post(handlers::apply_changes))
        .route("/sync/chunk", post(handlers::chunk))
        .route("/sync/applyChunk", post(handlers::apply_chunk))
        .route("/sync/sanityCheck2", post(handlers::sanity_check))
        .route("/sync/finish", post(handlers::finish_sync))
        .route("/sync/abort", post(handlers::abort_sync))
        // Full sync endpoints
        .route("/sync/upload", post(handlers::upload_collection))
        .route("/sync/download", post(handlers::download_collection))
        // Media sync endpoints
        .route("/msync/begin", get(handlers::media_begin))
        .route("/msync/mediaChanges", post(handlers::media_changes))
        .route("/msync/upload/:filename", post(handlers::media_upload))
        .route("/msync/download/:filename", get(handlers::media_download))
        // Add state and tracing
        .with_state(state)
        .layer(TraceLayer::new_for_http());

    // Start server
    let addr = format!("{}:{}", config.host, config.port);
    let listener = tokio::net::TcpListener::bind(&addr).await?;
    tracing::info!("Server listening on {}", addr);

    axum::serve(listener, app).await?;

    Ok(())
}
