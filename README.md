# ft_transcendence

> *This project has been created as part of the 42 curriculum by [aurgeorg], [bozil], [jfranc], [lfiorell].*

## 1. Description
A collaborative streaming web platform where users can share a movie catalog with their contacts and join watch rooms to watch films together, chat in real time, and connect via webcam.

---

## 2. Team Organization & Roles

| Member | Login | Role(s) | Key Responsibilities |
| :--- | :--- | :--- | :--- |
| [Name 1] | `@login1` | Product Owner (PO) / Developer | Product vision, backlog prioritization, [features...] |
| [Name 2] | `@login2` | Project Manager (PM) / Developer | Sprint coordination, planning, QA tracking, [features...] |
| [Name 3] | `@login3` | Technical Lead / Architect | System architecture, stack choices, code reviews, [features...] |
| [Name 4] | `@login4` | Developer | [Assigned modules and features...] |

### Project Management & Workflow
- **Communication:** [e.g., Discord / weekly sync meetings]
- **Task Tracking:** [e.g., GitHub Issues / Projects]
- **Code Quality:** [e.g., Pull Requests, peer reviews, Chrome console & HTTPS checks]

---

## 3. Technical Stack & Architecture

| Layer | Technology | Purpose |
| :--- | :--- | :--- |
| **Frontend** | Svelte 5, SvelteKit, TypeScript, Sass, Vite, Node adapter | Web UI, routing, server-side page loads and form actions |
| **Internationalization** | Paraglide JS and Inlang | English, French and Spanish interface messages |
| **Backend services** | Rust 2024, Tokio, Rocket, Tonic | HTTP services and gRPC APIs |
| **API contracts** | Protocol Buffers, Buf, ConnectRPC | Shared typed service contracts; generated TypeScript and Rust clients |
| **Database and cache** | PostgreSQL 18 with pgvector, Diesel, Redis 8 | Persistent application data, vector search and session-related state |
| **Authentication** | OpenID Connect and email/password flows | Provider login, account registration and session handling |
| **Media toolchain** | FFmpeg, ffprobe and metadata-provider plugins | Media probing/import, metadata enrichment and range-enabled original-file delivery |
| **Testing** | Vitest, Playwright, Rust tests | Frontend component/browser tests and backend tests |
| **Infrastructure** | Docker Compose, Nginx, nginx-proxy, acme-companion | Containerized stack with reverse proxy and automatic TLS for public hostnames |
| **Embeddings** | Ollama with `nomic-embed-text` | Local 768-dimensional embeddings for recommendation refresh |

### Architecture Overview

```text
Browser
  └── Nginx proxy (ports 80/443)
        ├── SvelteKit web app
        ├── OIDC/auth service
        ├── WebSocket chat service
        └── Media file server

SvelteKit ── User and recommendation gRPC services ── PostgreSQL (pgvector)
OIDC/auth ── PostgreSQL + Redis
Importer ── PostgreSQL + shared media volume
Recommendation worker ── PostgreSQL + Ollama (`nomic-embed-text`)
Nginx proxy ── acme-companion (automatic public certificates)
```

The browser uses SvelteKit for pages and server-side actions. Server-side TypeScript calls the
user and recommendation services over gRPC using ConnectRPC-generated clients. The authentication
service handles account and session endpoints, while PostgreSQL is shared by the backend services.
Nginx routes web, auth, chat, and media traffic by path. The user and recommendation gRPC services,
importer, database, cache, embedding service, and recommendation worker remain internal to Compose.
The importer moves source videos into a shared media volume; the media server validates the user's
session with the authentication service before streaming stored tracks with byte-range support.
Ollama downloads the configured embedding model on first startup.

The watch-room page remains a UI/demo using a sample video. Synchronized playback and WebRTC
voice/video are not implemented.

---

## 4. Project Modules & Evaluation Status

The table below describes the implementation visible in this repository and its example Compose
stack. It is not a claim that the project has earned a particular 42 module score: verify module
names, Major/Minor classification and points against the subject used for your evaluation.

| Project module | Current implementation | Status |
| :--- | :--- | :--- |
| Web application and backend | SvelteKit frontend; Rust services using Rocket and Tonic/gRPC | Implemented |
| Authentication | Email/password registration and login, plus configurable OpenID Connect providers; sessions use the auth service | Implemented; provider credentials required |
| Internationalization (i18n) | Paraglide JS/Inlang, English, French and Spanish, with a language selector | Implemented |
| Profiles and profile images | Profile editing, username availability checks, age bracket, bio, avatar/banner URL or upload | Implemented |
| Friend/contact data | User service can return a user's friend list; full friend-request management is not exposed by the current service API | Partial |
| Real-time chat | Rust WebSocket server with binary Protobuf frames, channel membership, message history in memory, edit/delete and replies | Prototype; included in Compose, while the UI currently uses demo identity data |
| Recommendations | Trending, personalized and similar-title endpoints; recommendation UI; co-occurrence and embedding-based backend logic | Partial; worker and Ollama are included in Compose, but provider keys and imported data affect results |
| Profile image upload | Validated PNG/JPEG/GIF/WebP avatar and banner uploads, up to 5 MiB per file, stored on the web service filesystem | Implemented |
| Notifications | No complete create/update/delete notification module is present | Not implemented |
| Media library and streaming | Importer, metadata enrichment, media-track database, and session-protected byte-range file server | Included in Compose; not yet integrated into the demo watch-room page |
| Watch room | Watch-room layout and sample video player | Demo only; no synchronized playback or WebRTC voice/video |

#### Internationalization (i18n)

The locale configuration is in `svelte/project.inlang/settings.json`, and the three message
catalogs are in `svelte/messages/`. Paraglide generates the typed `m.*` message functions during
the Vite build. The SvelteKit server middleware resolves the request locale, and the language
selector in the shared layout lets users switch between English, French and Spanish. Titles and
descriptions returned as movie data by external services are not interface messages; their
language depends on the data provider.

### Justification for Modules of Choice *(if applicable)*
- **Candidate module:** Personalized movie recommendation system.
- **Motivation:** Help users discover titles through trending, profile-based and similar-title suggestions.
- **Technical approach:** A Rust/Tonic service exposes recommendation APIs. PostgreSQL stores
  interaction and recommendation data; pgvector supports embedding similarity, with
  co-occurrence-based fallbacks. A separate worker backfills embeddings and refreshes cached
  recommendations.
- **Current limitation:** The worker and local embedding provider are included in the Compose
  example. Treat the module as partial until the full recommendation flow is demonstrated with
  imported media and user activity.
- **Evaluation:** Confirm the custom-module choice and its Major/Minor points with the official
  subject and your evaluator; this README does not claim points as already awarded.

---

## 5. Installation & Usage

### Prerequisites
- Docker Engine and Docker Compose v2

### Setup & Launch
1. Clone the repository and enter the Compose example directory:
   ```bash
   git clone https://github.com/cliftontoaster-reid/ft_transcendence.git
   cd ft_transcendence
   cd example
   ```
2. Create a local environment file from the example. If `example/.env` already exists, keep it
   and edit it rather than overwriting it:
   ```bash
   cp -n .env.example .env
   ```
3. Configure the OIDC provider in `example/oidc.toml` and its secret in `example/.env`. Register
   `http://localhost/auth/callback` as the provider callback URL. Change the example
   PostgreSQL credentials before using the stack beyond local development.
4. Build and start the services:
   ```bash
   docker compose up --build
   ```
5. Open the web app at [http://localhost](http://localhost). Nginx routes authentication,
   chat, and media traffic through the same host.

To import media, copy files into the importer container and run a scan:

```bash
docker compose cp /path/to/video.mkv importer:/import/
docker compose exec importer dionysus-importer scan /import
```

Imported originals are moved into the shared `media-data` volume. The media server checks for a
valid login session before streaming tracks with byte-range support; all logged-in users can access
media by UUID.
PostgreSQL and Redis data remain under `example/data/`; Ollama models, imported media, and ACME
state use named Docker volumes. Profile image uploads are stored under `svelte/uploads/`.

For a public deployment, set `PUBLIC_HOST` to a DNS name that resolves to the host, set
`PUBLIC_SCHEME=https`, `CHAT_SCHEME=wss`, `LETSENCRYPT_HOST` to the same hostname, provide
`LETSENCRYPT_EMAIL`, set `CHAT_ALLOWED_ORIGINS=https://<PUBLIC_HOST>`, and set
`SESSION_COOKIE_SECURE=true` in `example/.env`. Allow inbound ports 80 and 443 and configure the
OIDC provider callback, `redirect_uris`, and `post_login_redirect` in `example/oidc.toml` for that
hostname. Let's Encrypt cannot issue certificates for `localhost`; the default local stack
therefore runs over HTTP. The proxy and ACME companion require access to the Docker socket for
container discovery and certificate management.

Stop the stack with `docker compose down`. Do not commit local environment files, provider
secrets, or user-uploaded data.

### Frontend development and checks

For local frontend development, install Bun and the Buf CLI. Run these commands from `svelte/`:

```bash
bun install
bun run dev
bun run check
bun run test:unit --run
```

The development server generates Protobuf clients before starting. The backend services required
by the pages must also be running for authentication, profile and recommendation features to
work.