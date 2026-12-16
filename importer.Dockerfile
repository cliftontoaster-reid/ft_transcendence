FROM rust:1-bookworm AS builder

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	build-essential \
	pkg-config \
	libpq-dev \
	libssl-dev \
	protobuf-compiler \
	libprotobuf-dev \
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
RUN cargo build --release --locked -p dionysus_media_importer --bin dionysus-importer

FROM debian:bookworm-slim AS production

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	ca-certificates \
	ffmpeg \
	libpq5 \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /app

ENV MEDIA_ROOT=/media \
	IMPORT_DIR=/import \
	ROCKET_ADDRESS=0.0.0.0 \
	ROCKET_PORT=8000

COPY --from=builder /workspace/server/target/release/dionysus-importer /usr/local/bin/dionysus-importer

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
	CMD bash -c 'echo > /dev/tcp/127.0.0.1/8000'

CMD ["dionysus-importer", "serve"]
