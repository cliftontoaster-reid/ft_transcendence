COMPOSE ?= docker compose
COMPOSE_FILE ?= example/compose.yml
ENV_FILE ?= example/.env
ENV_EXAMPLE ?= example/.env.example
CERT_DIR ?= example/certs
CERT_SCRIPT ?= scripts/generate-self-signed-cert.sh
RUST_IMAGE ?= dionysus-rust:workspace

# Load PUBLIC_HOST/ports from env file when present (for cert generation).
PUBLIC_HOST := $(shell [ -f $(ENV_FILE) ] && sed -n 's/^PUBLIC_HOST=//p' $(ENV_FILE) | tail -n1)
HTTP_PORT := $(shell [ -f $(ENV_FILE) ] && sed -n 's/^HTTP_PORT=//p' $(ENV_FILE) | tail -n1)
HTTPS_PORT := $(shell [ -f $(ENV_FILE) ] && sed -n 's/^HTTPS_PORT=//p' $(ENV_FILE) | tail -n1)
PUBLIC_HOST := $(if $(PUBLIC_HOST),$(PUBLIC_HOST),localhost)
HTTP_PORT := $(if $(HTTP_PORT),$(HTTP_PORT),8080)
HTTPS_PORT := $(if $(HTTPS_PORT),$(HTTPS_PORT),4443)

DC := $(COMPOSE) --env-file $(ENV_FILE) -f $(COMPOSE_FILE)

.PHONY: help all env certs pull build build-rust up down restart logs ps clean

help:
	@echo "Targets:"
	@echo "  make env       Create $(ENV_FILE) from $(ENV_EXAMPLE) if missing"
	@echo "  make certs     Generate self-signed certs in $(CERT_DIR) (host openssl, no Docker)"
	@echo "  make pull      Pull prebuilt images (postgres/redis/ollama/nginx)"
	@echo "  make submodule Clones the necessary libraries used by this project."
	@echo "  make build-rust  Build shared Rust workspace image ($(RUST_IMAGE))"
	@echo "  make build     Build local service images"
	@echo "  make up        Start the stack (detached); generates certs/env if needed"
	@echo "  make down      Stop the stack"
	@echo "  make restart   Restart the stack"
	@echo "  make logs      Follow service logs"
	@echo "  make ps        Show service status"
	@echo "  make clean     Stop stack and remove local certs (keeps data volumes/images)"
	@echo ""
	@echo "Default: make all (certs + build + up)"
	@echo "App URL: https://$(PUBLIC_HOST):$(HTTPS_PORT) (HTTP $(HTTP_PORT) redirects via proxy config)"

all: certs build up

env:
	@if [ ! -f "$(ENV_FILE)" ]; then \
		cp "$(ENV_EXAMPLE)" "$(ENV_FILE)"; \
		echo "Created $(ENV_FILE) from $(ENV_EXAMPLE)"; \
	else \
		echo "$(ENV_FILE) already exists"; \
	fi

certs: env
	@mkdir -p "$(CERT_DIR)"
	@CERT_DIR="$(CERT_DIR)" SELF_SIGNED_DOMAINS="$(PUBLIC_HOST),localhost,127.0.0.1" "$(CERT_SCRIPT)"
	@echo "Certs ready in $(CERT_DIR)"

pull: env
	$(DC) pull

submodule:
	git submodule init
	git submodule update

build-rust: submodule
	docker build -f rust.Dockerfile -t $(RUST_IMAGE) .

build: env build-rust
	$(DC) build

up: certs
	$(DC) up -d

down:
	$(DC) down

restart: down up

logs:
	$(DC) logs -f

ps:
	$(DC) ps

clean: down
	rm -f "$(CERT_DIR)/default.crt" "$(CERT_DIR)/default.key"
	@echo "Removed local certs from $(CERT_DIR)"
