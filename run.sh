#!/bin/bash

# Start Anki WebDAV Sync Server with environment variables

# WebDAV Configuration
export WEBDAV_URL="http://localhost:8080/webdav"
export WEBDAV_USER="admin"
export WEBDAV_PASS="password"

# Anki User Configuration
export SYNC_USER="ankiuser"
export SYNC_PASS="ankipass"

# Logging
export RUST_LOG="anki_webdav_sync=info,tower_http=debug"

# Run the server
cargo run --release
