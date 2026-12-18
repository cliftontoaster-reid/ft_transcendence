# Dockerfile - oidc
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

ARG RUST_IMAGE=dionysus-rust:workspace
FROM ${RUST_IMAGE} AS rust

FROM debian:bookworm-slim AS production

RUN apt-get update \
	&& apt-get install -y --no-install-recommends \
	ca-certificates \
	curl \
	libpq5 \
	&& apt-get clean \
	&& rm -rf /var/lib/apt/lists/*

WORKDIR /app

ENV ROCKET_ADDRESS=0.0.0.0 \
	ROCKET_PORT=8000 \
	OIDC_CONFIG=/etc/dionysus/oidc.toml

RUN mkdir -p /etc/dionysus

COPY --from=rust /workspace/server/target/release/dionysus_oidc /usr/local/bin/dionysus_oidc

EXPOSE 8000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
	CMD curl -s -o /dev/null -w '%{http_code}' http://127.0.0.1:8000/auth/session | grep -q 401

CMD ["dionysus_oidc"]
