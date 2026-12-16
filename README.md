# ft_transcendence — Dionysus

> *This project has been created as part of the 42 curriculum by `aurgeorg`, `bozil`, `jfranc`, `lfiorell`.*

## 1. Description
**Dionysus** is a collaborative streaming web platform where users can share a movie catalog with their contacts and join synchronized watch rooms to watch films together and chat in real time.

---

## 2. Team Organization & Roles

| Member | Login | Role(s) | Key Responsibilities |
| :--- | :--- | :--- | :--- |
| Bastien | `bozil` | Product Owner / Developer | Product presentation & user flow, user management, auth, Discord OAuth 2.0, profiles & friends |
| Aurélia | `aurgeorg` | Project Manager / Developer | Sprint coordination, subject/module compliance, QA & Playwright testing, i18n, frontend UI |
| Léo | `lfiorell` | Technical Lead / Developer | Technical architecture, backend/real-time/database & core platform features |
| Julien | `jfranc` | Developer | Frontend UI (Watch Room & chat UI, search bar, carousel), frontend tooling & code reviews |

---

### Team Contributions

## Bastien (`bozil`) — Product Owner (PO) / Developer

Contributions to **IV.1 Web — User interaction** and **IV.2 User Management**:

- Built the user-facing profile creation, display, and editing experience, including the complete profile-edit page.
- Implemented the friends-list interactions and compact profile previews shown without leaving the current page.
- Contributed to private messaging and added the green online indicator and red unread-message indicator in the friends list.
- Added the ability to invite a friend to a Watch Room through a private message *(Watch Room and general chat were implemented with `@jfranc` & `@aurgeorg`)*.
- Worked across the Svelte frontend and Rust backend to connect authentication and user data, including email login, online status, and chat-related user information.
- Integrated the Discord OAuth 2.0 login flow.

---

## Aurélia (`aurgeorg`) — Project Manager & Frontend / QA
- **Project coordination:** Kanban board tracking on GitHub Project, subject/module compliance verification, and collaborative `README.md` & documentation writing.
- **Frontend:** Built core UI components including Chat, Video Player, Contacts Sidebar, Overview, and Main Layout.
- **Internationalization (i18n):** Multi-language setup and translations using Paraglide.
- **Responsive UI & Legal:** Responsive layout adjustments (including mobile burger menu) and Privacy Policy & Terms of Service pages.
- **Cross-browser testing:** Playwright end-to-end test suite (`chromium`, `firefox`, `webkit`) and browser compatibility documentation (`docs/browser-testing.md`).

---

## Julien (`jfranc`) — Developer

Contributions to **IV.1 Web (Frameworks, Real-Time WebSockets, User Interaction)**:

- **Watch Room & Room Chat UI:** Built the collaborative Watch Room interface in SvelteKit, including sliding panel transitions and live room chat bar controls (in collaboration with `@aurgeorg`).
- **Catalog Discovery (Search Bar & Carousel):** Implemented the movie catalog search bar and interactive media carousel components for browsing and finding films across the platform.
- **Frontend Architecture & Tooling:** Structured the SvelteKit + Vite + Bun frontend environment, typography/UI styling, and Protocol Buffers (`buf`) integration for typed client-server messaging.
- **Repository & Integration Workflow:** Managed feature branch integration, upstream `main` merges, and cross-team code reviews.

---

## Léo (`lfiorell`) — Technical Lead & Architect / Developer
**[À COMPLÉTER]**





---

### Project Management & Workflow
- **Communication:** Discord for daily coordination, quick syncs, and sharing blockers.
- **Task Tracking:** GitHub Issues and GitHub Projects (Kanban board) to organize tasks, track progress, and verify module requirements.
- **Code Quality & Integration:** Feature branches merged via Pull Requests with peer code reviews, automated Playwright cross-browser checks (`chromium`, `firefox`, `webkit`), and HTTPS/console verification.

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

## 4. Architecture Overview

The client browser communicates over HTTPS/WSS with the reverse proxy, which routes web traffic to the **SvelteKit 5** frontend (handling SSR and client-side rendering) and API/WebSocket traffic to the **Rust** backend. Structured messages between client and server are serialized using **Protocol Buffers (Protobuf)**, while persistent application data is stored in the relational database through the ORM layer.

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
- **Interactive Repository Diagram:** [View on GitDiagram](https://gitdiagram.com/cliftontoaster-reid/ft_transcendence)


### Database Schema

**[À COMPLÉTER]**


---

## 5. Modules & Points Breakdown

### Summary & Point Calculation
- **Major module:** `2 points`
- **Minor module:** `1 point`
- **Minimum required:** `14 points`
- **Total achieved:** `16 points` *(5 Majors + 6 Minors)*

| Category | Module | Type | Points | Login(s) |
| :--- | :--- | :---: | :---: | :--- |
| **IV.1 Web** | Use a framework for both frontend and backend | Major | 2 | `lfiorell`, `aurgeorg`, `jfranc`, `bozil` |
| **IV.1 Web** | Implement real-time features using WebSockets | Major | 2 | `lfiorell` |
| **IV.1 Web** | Allow users to interact with other users (chat, profiles, friends) | Major | 2 | `lfiorell`, `aurgeorg`, `jfranc`, `bozil` |
| **IV.1 Web** | Use an ORM for the database | Minor | 1 | `lfiorell` |
| **IV.1 Web** | Server-Side Rendering (SSR) | Minor | 1 | `lfiorell` |
| **IV.1 Web** | Support for multiple languages (at least 3 languages) | Minor | 1 | `aurgeorg` |
| **IV.1 Web** | Support for additional browsers | Minor | 1 | `aurgeorg` |
| **IV.2 User Management** | Standard user management and authentication | Major | 2 | `bozil` |
| **IV.2 User Management** | Remote authentication with OAuth 2.0 | Minor | 1 | `bozil` |
| **IV.4 Artificial Intelligence** | Recommendation system using machine learning | Major | 2 | **[À COMPLÉTER : login]** |
| **IV.8 Data and Analytics** | Data export and import functionality | Minor | 1 | **[À COMPLÉTER : login]** |
| **TOTAL** | | | **16 pts** | |

---

### Module Details

#### 1. Frontend & Backend Frameworks — Major (`2 pts`)
- **Logins:** `lfiorell`, `aurgeorg`, `jfranc`, `bozil`
- **Justification:** Using dedicated modern frameworks provides strong type safety, clear architectural separation, and reliable performance across the entire stack.
- **Implementation:** The frontend is built with **SvelteKit 5** and **TypeScript**, handling routing, reactive state, and UI components. The backend is powered by **Rust**, exposing structured APIs and communicating via **Protocol Buffers (Protobuf)** and HTTP/WSS.

#### 2. Real-Time Features using WebSockets — Major (`2 pts`)
- **Logins:** `lfiorell`
- **Justification:** A collaborative watch room platform requires instant synchronization of playback events, room presence, and live chat messages across all connected clients.
- **Implementation:** Implemented persistent **WebSocket (`WSS`)** connections managed by the Rust backend through the HTTPS reverse proxy. Events are broadcast efficiently to room participants, with automatic reconnection handling and graceful cleanup on disconnect.

#### 3. User Interaction (Chat, Profiles, Friends) — Major (`2 pts`)
- **Logins:** `lfiorell`, `aurgeorg`, `jfranc`, `bozil`
- **Justification:** Social interaction is core to sharing movie catalogs and watching films together with contacts.
- **Implementation:** Users can view other members' profiles, send and accept friend requests, see their friends list with live status and unread indicators, and exchange real-time messages in watch rooms and private conversations.

#### 4. Database ORM — Minor (`1 pt`)
- **Logins:** `lfiorell`
- **Justification:** Using an ORM ensures type-safe database queries, structured schema migrations, and protection against SQL injection.
- **Implementation:** All database entities (users, friendships, messages, catalog metadata, notifications) are modeled and queried through the ORM layer with versioned migrations.

#### 5. Server-Side Rendering (SSR) — Minor (`1 pt`)
- **Logins:** `lfiorell`
- **Justification:** SSR improves initial page load speed, ensures proper metadata rendering, and provides seamless navigation across routes.
- **Implementation:** Leveraged **SvelteKit's native SSR** (`+page.server.ts` / `+layout.server.ts`) to fetch session state and initial catalog data on the server before hydrating the client.

#### 6. Multi-Language Support (i18n — 3+ Languages) — Minor (`1 pt`)
- **Logins:** `aurgeorg`
- **Justification:** Making the platform accessible in multiple languages improves usability for an international audience.
- **Implementation:** Integrated **Paraglide JS** with complete translation dictionaries (`en.json`, `fr.json`, `es.json`) and a persistent UI language switcher. All user-facing strings use typed message keys rather than hardcoded text.

#### 7. Additional Browser Compatibility — Minor (`1 pt`)
- **Logins:** `aurgeorg`
- **Justification:** Core pages, responsive layouts, and interactive UI flows must render and behave consistently across major browser engines.
- **Implementation:** Configured and ran automated **Playwright** end-to-end test suites across **Chromium**, **Firefox**, and **WebKit**, and documented the cross-browser test coverage and results in `docs/browser-testing.md`.

#### 8. Standard User Management & Authentication — Major (`2 pts`)
- **Logins:** `bozil`
- **Justification:** Secure account management, profile customization, and live presence indicators are essential for user identity and trust.
- **Implementation:** Implemented registration, hashed password authentication, secure session cookies, profile editing, custom avatar uploads (with a default fallback avatar), friend management, and real-time online/offline status tracking.

#### 9. Remote Authentication with OAuth 2.0 — Minor (`1 pt`)
- **Logins:** `bozil`
- **Justification:** Allowing users to sign in with an external provider simplifies onboarding without managing extra passwords.
- **Implementation:** Integrated **Discord OAuth 2.0** authentication flow, handling authorization callbacks, token exchange on the backend, and automatic account linking or creation.

#### 10. Recommendation System using Machine Learning — Major (`2 pts`)
- **Logins:** `lfiorell`
- **Justification:** Helping users discover relevant films based on their watch history and preferences increases engagement across shared catalogs.
- **Implementation:** Built a recommendation engine using collaborative/content-based filtering on user interactions (watched films, ratings, shared catalog activity) that updates recommendations dynamically as new user behavior is recorded.

#### 11. Data Export & Import Functionality — Minor (`1 pt`)
- **Logins:** `lfiorell`
- **Justification:** Users and administrators benefit from portable data backups and bulk catalog or user-data transfers.
- **Implementation:** Added endpoints and UI controls to export data in structured formats (**JSON**, **CSV**) and bulk-import records with strict schema validation and error reporting.

---

## 6. Instructions

### Build & Run

```bash
# Build the containers
docker compose build

# Start the application
docker compose up
```

---

## 7. Features List

| Feature | Description | Owner(s) |
| :--- | :--- | :--- |
| **User Authentication & Profiles** | User registration, secure login, session management, and customizable user profiles with avatars. | `bozil`, `lfiorell` |
| **Contacts & Social System** | Search users, send/accept friend requests, view online status, and share movie recommendations with contacts. | `bozil` |
| **Collaborative Watch Rooms** | Join synchronized watch rooms with real-time playback and live room chat. | `jfranc`, `aurgeorg` |
| **Real-Time Chat** | Instant messaging inside watch rooms and direct messages between connected users via WebSockets. | `jfranc`, `aurgeorg`, `lfiorell` |
| **Movie Catalog & Search** | Browse available films via interactive carousels, view movie details, and search titles across the platform. | `jfranc`, `lfiorell` |
| **Internationalization (i18n)** | Full multi-language interface support (English, French, Spanish) powered by Paraglide. | `aurgeorg` |
| **Legal & Privacy Pages** | Accessible Privacy Policy and Terms of Service pages integrated into the platform. | `aurgeorg` |

## 8. Resources


### Documentation & References
- [SvelteKit Documentation](https://svelte.dev/docs/kit)
- [Paraglide JS (i18n)](https://inlang.com/m/gerre34r/library-inlang-paraglideJs)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust link] https://rustlink.io/home
- [Playwright Documentation](https://playwright.dev/docs/intro)

GitHub Copilot: Used for automated code reviews, identifying potential bugs, and suggesting refactoring improvements across pull requests.


