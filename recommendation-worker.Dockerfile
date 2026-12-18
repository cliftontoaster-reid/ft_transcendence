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

COPY --from=rust /workspace/server/target/release/dionysus_recommender /usr/local/bin/dionysus_recommender

CMD ["dionysus_recommender"]
