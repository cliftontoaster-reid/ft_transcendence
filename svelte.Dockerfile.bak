# Dockerfile - svelte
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


FROM bufbuild/buf:latest AS buf-build

WORKDIR /workspace

COPY ./proto .
COPY ./third_party/googleapis/google/type/date.proto ./google/type/date.proto
COPY ./third_party/googleapis/google/type/datetime.proto ./google/type/datetime.proto
RUN buf generate --template '{"version":"v2","plugins":[{"remote":"buf.build/bufbuild/es:v2.15.0","out":"gen"}]}'


FROM oven/bun:alpine AS build

WORKDIR /workspace

COPY ./svelte/package.json ./svelte/bun.lock ./
RUN bun install --frozen-lockfile --ignore-scripts

COPY ./svelte .
COPY --from=buf-build /workspace/gen ./src/lib/proto

RUN bun run prepare && bun run vite build

FROM oven/bun:alpine AS production

WORKDIR /app

ENV NODE_ENV=production
ENV HOST=0.0.0.0
ENV PORT=3000

COPY ./svelte/package.json ./svelte/bun.lock ./
RUN bun install --frozen-lockfile --production --ignore-scripts

COPY --from=build /workspace/build ./build

EXPOSE 3000

HEALTHCHECK --interval=30s --timeout=5s --start-period=10s --retries=3 \
  CMD ["bun", "-e", "fetch('http://127.0.0.1:3000/health').then(r => process.exit(r.ok ? 0 : 1)).catch(() => process.exit(1))"]

CMD ["bun", "build/index.js"]
