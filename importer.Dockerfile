# Dockerfile - media importer / watcher
# Copyright (C) 2026 Clifton Toaster Reid
#
# This program is free software: you can redistribute it and/or modify
# it under the terms of the GNU Affero General Public License as
# published by the Free Software Foundation, either version 3 of the
# License, or (at your option) any later version.
#
# This program is distributed in the hope that it will be useful,
# but WITHOUT ANY WARRANTY; without even the implied warranty of
# MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
# GNU Affero General Public License for more details.
#
# You should have received a copy of the GNU Affero General Public License
# along with this program. If not, see <https://www.gnu.org/licenses/>.

# --- Stage 1: Build the Rust importer binary ---
FROM rust:1-bookworm AS builder

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	build-essential \
	pkg-config \
	libssl-dev \
	protobuf-compiler \
	libprotobuf-dev \
	libpq-dev \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

COPY ./server/Cargo.toml ./server/Cargo.lock ./server/diesel.toml ./server/
COPY ./server/crates ./server/crates
COPY ./server/plugins ./server/plugins
COPY ./server/migrations ./server/migrations
COPY ./proto ./proto
COPY ./third_party/googleapis ./third_party/googleapis

RUN mkdir -p /workspace/third_party/googleapis/google/protobuf \
	&& cp /usr/include/google/protobuf/*.proto /workspace/third_party/googleapis/google/protobuf/

WORKDIR /workspace/server
RUN cargo build -j 2 --release --locked -p dionysus_media_importer \
	&& rustup target add wasm32-wasip2 \
	&& cargo build -j 2 --release --locked --target wasm32-wasip2 -p dionysus_plugin_tvmaze

# --- Stage 2: Production image ---
FROM debian:bookworm-slim AS production

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	ca-certificates \
	curl \
	libpq5 \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /app

ENV MEDIA_ROOT=/app/media
ENV IMPORT_DIR=/incoming
ENV PLUGINS_DIR=/app/plugins

RUN mkdir -p /app/media /incoming /app/plugins

COPY --from=builder /workspace/server/target/release/dionysus-importer /usr/local/bin/dionysus-importer
COPY --from=builder /workspace/server/target/wasm32-wasip2/release/dionysus_plugin_tvmaze.wasm /app/plugins/dionysus_plugin_tvmaze.wasm

CMD ["dionysus-importer", "watch"]
