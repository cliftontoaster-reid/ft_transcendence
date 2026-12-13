FROM rust:1-bookworm AS builder

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	build-essential \
	libprotobuf-dev \
	protobuf-compiler \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /workspace

COPY ./server/Cargo.toml ./server/Cargo.lock ./server/
COPY ./server/crates ./server/crates
COPY ./server/plugins ./server/plugins
COPY ./server/migrations ./server/migrations
COPY ./proto ./proto
COPY ./third_party/googleapis ./third_party/googleapis

RUN mkdir -p /workspace/third_party/googleapis/google/protobuf \
	&& cp /usr/include/google/protobuf/*.proto /workspace/third_party/googleapis/google/protobuf/

WORKDIR /workspace/server
RUN cargo build --release --locked -p dionysus_chat

FROM debian:bookworm-slim AS production

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	ca-certificates \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

COPY --from=builder /workspace/server/target/release/dionysus_chat /usr/local/bin/dionysus_chat

ENV AUTH_SERVICE_URL=http://oidc:8000 \
	CHAT_ALLOWED_ORIGINS=http://localhost:3000,http://localhost:5173

EXPOSE 9001

CMD ["dionysus_chat"]
