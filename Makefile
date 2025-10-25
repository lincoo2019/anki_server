.PHONY: help build run test clean docker-build docker-run install check fmt

help: ## Show this help message
	@echo 'Usage: make [target]'
	@echo ''
	@echo 'Available targets:'
	@awk 'BEGIN {FS = ":.*?## "} /^[a-zA-Z_-]+:.*?## / {printf "  %-15s %s\n", $$1, $$2}' $(MAKEFILE_LIST)

build: ## Build the project in release mode
	cargo build --release

run: ## Run the server
	cargo run --release

dev: ## Run the server in development mode
	cargo run

test: ## Run tests
	cargo test

test-server: ## Test the running server with Python script
	python test_server.py

clean: ## Clean build artifacts
	cargo clean
	rm -rf data/

check: ## Run cargo check
	cargo check

fmt: ## Format code
	cargo fmt

clippy: ## Run clippy linter
	cargo clippy -- -D warnings

docker-build: ## Build Docker image
	docker build -t anki-webdav-sync:latest .

docker-run: ## Run Docker container
	docker run -d \
		-p 27701:27701 \
		-e WEBDAV_URL=${WEBDAV_URL} \
		-e WEBDAV_USER=${WEBDAV_USER} \
		-e WEBDAV_PASS=${WEBDAV_PASS} \
		-e SYNC_USER=${SYNC_USER} \
		-e SYNC_PASS=${SYNC_PASS} \
		-v ./data:/app/data \
		--name anki-sync \
		anki-webdav-sync:latest

docker-stop: ## Stop Docker container
	docker stop anki-sync
	docker rm anki-sync

docker-compose-up: ## Start with docker-compose
	docker-compose up -d

docker-compose-down: ## Stop docker-compose services
	docker-compose down

docker-logs: ## Show Docker container logs
	docker logs -f anki-sync

install: build ## Install the binary to /usr/local/bin (requires sudo)
	sudo cp target/release/anki_webdav_sync /usr/local/bin/

install-service: ## Install systemd service (Linux only)
	sudo cp anki-webdav-sync.service /etc/systemd/system/
	sudo systemctl daemon-reload
	sudo systemctl enable anki-webdav-sync
	sudo systemctl start anki-webdav-sync

uninstall-service: ## Uninstall systemd service
	sudo systemctl stop anki-webdav-sync
	sudo systemctl disable anki-webdav-sync
	sudo rm /etc/systemd/system/anki-webdav-sync.service
	sudo systemctl daemon-reload

status: ## Check service status
	sudo systemctl status anki-webdav-sync

logs: ## Show service logs
	sudo journalctl -u anki-webdav-sync -f

config: ## Create config from example
	cp config.example.toml config.toml
	@echo "Please edit config.toml with your settings"

all: clean build ## Clean and build

.DEFAULT_GOAL := help
