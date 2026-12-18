ARG RUST_IMAGE=dionysus-rust:workspace
FROM ${RUST_IMAGE} AS rust

FROM debian:bookworm-slim AS production

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	ca-certificates \
	libpq5 \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /app

ENV MEDIA_ROOT=/media \
	ROCKET_ADDRESS=0.0.0.0 \
	ROCKET_PORT=8001

COPY --from=rust /workspace/server/target/release/dionysus_media_server /usr/local/bin/dionysus_media_server

EXPOSE 8001

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
	CMD bash -c 'echo > /dev/tcp/127.0.0.1/8001'

CMD ["dionysus_media_server"]
