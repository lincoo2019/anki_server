@echo off
REM Start Anki WebDAV Sync Server with environment variables

REM WebDAV Configuration
set WEBDAV_URL=http://localhost:8080/webdav
set WEBDAV_USER=admin
set WEBDAV_PASS=password

REM Anki User Configuration
set SYNC_USER=ankiuser
set SYNC_PASS=ankipass

REM Logging
set RUST_LOG=anki_webdav_sync=info,tower_http=debug

REM Run the server
cargo run --release
