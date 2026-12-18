ARG RUST_IMAGE=dionysus-rust:workspace
FROM ${RUST_IMAGE} AS rust

FROM debian:bookworm-slim AS production

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	ca-certificates \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

COPY --from=rust /workspace/server/target/release/dionysus_chat /usr/local/bin/dionysus_chat

ENV AUTH_SERVICE_URL=http://oidc:8000 \
	CHAT_ALLOWED_ORIGINS=http://localhost:3000,http://localhost:5173

EXPOSE 9001

CMD ["dionysus_chat"]
