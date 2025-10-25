FROM rust:1.75 as builder

WORKDIR /app

# Copy manifests
COPY Cargo.toml ./

# Create dummy source to cache dependencies
RUN mkdir src && \
    echo "fn main() {}" > src/main.rs && \
    cargo build --release && \
    rm -rf src

# Copy actual source
COPY src ./src

# Build for release
RUN cargo build --release

# Runtime stage
FROM debian:bookworm-slim

RUN apt-get update && \
    apt-get install -y ca-certificates && \
    rm -rf /var/lib/apt/lists/*

WORKDIR /app

# Copy the binary
COPY --from=builder /app/target/release/anki_webdav_sync /usr/local/bin/anki_webdav_sync

# Create data directory
RUN mkdir -p /app/data

# Expose port
EXPOSE 27701

# Set environment
ENV RUST_LOG=anki_webdav_sync=info

# Run the server
CMD ["anki_webdav_sync"]
