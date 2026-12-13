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
| **Media toolchain** | FFmpeg, ffprobe and metadata-provider plugins | Media probing/import, track handling, metadata enrichment and MPEG-DASH delivery components |
| **Testing** | Vitest, Playwright, Rust tests | Frontend component/browser tests and backend tests |
| **Infrastructure** | Dockerfiles and Docker Compose | Containerized local stack; the example does not include a reverse proxy or HTTPS termination |

### Architecture Overview

```text
Browser
  └── SvelteKit web app (Node adapter, port 3000)
        ├── OIDC/auth service (Rocket, port 8000)
        ├── User service (Rust/Tonic gRPC, port 50052)
        └── Recommendation service (Rust/Tonic gRPC, port 50053)
              └── PostgreSQL (pgvector)

OIDC/auth service ── PostgreSQL + Redis
```

The browser uses SvelteKit for pages and server-side actions. Server-side TypeScript calls the
user and recommendation services over gRPC using ConnectRPC-generated clients. The authentication
service handles account and session endpoints, while PostgreSQL is shared by the backend services.
The Compose example exposes the web app and authentication service on localhost; the user and
recommendation services are primarily intended for internal service-to-service traffic.

The repository also contains a Rust WebSocket chat server (port 9001) and media import, metadata,
encoding and MPEG-DASH delivery components. These are not started by `example/compose.yml`.
Likewise, the current watch-room page is a UI/demo using a sample video: synchronized playback and
WebRTC voice/video are not implemented there.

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
| Real-time chat | Rust WebSocket server with binary Protobuf frames, channel membership, message history in memory, edit/delete and replies | Prototype; separate server is not in the default Compose stack and the UI currently uses demo identity data |
| Recommendations | Trending, personalized and similar-title endpoints; recommendation UI; co-occurrence and embedding-based backend logic | Partial; the refresh/embedding worker is not in the default Compose stack |
| Profile image upload | Validated PNG/JPEG/GIF/WebP avatar and banner uploads, up to 5 MiB per file, stored on the web service filesystem | Implemented |
| Notifications | No complete create/update/delete notification module is present | Not implemented |
| Media library and streaming | Rust crates for importing/probing media, metadata enrichment, track processing and MPEG-DASH manifests/segments | Backend components present; not integrated into the default Compose stack or demo watch-room page |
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
- **Current limitation:** The web UI and recommendation API are in the Compose example, but the
  background worker and embedding provider are not. Treat the module as partial until those
  dependencies are configured and the full recommendation flow is demonstrated.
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
   `http://localhost:8000/auth/callback` as the provider callback URL. Change the example
   PostgreSQL credentials before using the stack beyond local development.
4. Build and start the services:
   ```bash
   docker compose up --build
   ```
5. Open the web app at [http://localhost:3000](http://localhost:3000). The authentication
   service is available at `http://localhost:8000`.

Stop the stack with `docker compose down`. PostgreSQL and Redis data are persisted under
`example/data/`; profile image uploads are stored under `svelte/uploads/`. Do not commit local
environment files, provider secrets or user-uploaded data.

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