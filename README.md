> _This project has been created as part of the 42 curriculum by `aurgeorg`, `bozil`, `jfranc`, `lfiorell`._

# ft_transcendence — Dionysus

## 1. Description

**Dionysus** is a collaborative streaming web platform where users can share a movie catalog with their contacts and join synchronized watch rooms to watch films together and chat in real time.

---

## 2. Team Organization & Roles

| Member  | Login      | Role(s)                     | Key Responsibilities                                                                                                                         |
| :------ | :--------- | :-------------------------- | :------------------------------------------------------------------------------------------------------------------------------------------- |
| Julien  | `jfranc`   | Product Owner / Developer   | Product presentation & user flow, frontend UI (Watch Room & chat UI, search bar, carousel), frontend tooling & code reviews |
| Aurélia | `aurgeorg` | Project Manager / Developer | Sprint coordination, subject/module compliance, QA & Playwright testing, i18n, frontend UI                                                   |
| Léo     | `lfiorell` | Technical Lead / Developer  | Technical architecture, backend/real-time/database & core platform features                                                                  |
| Bastien | `bozil`    | Developer                   | auth, Discord OAuth 2.0, user management, profiles & friends                                                                                                  |

---

### Team Contributions

## Bastien (`bozil`) — Developer

Contributions to **IV.1 Web — User interaction** and **IV.2 User Management**:

- Built the user-facing profile creation, display, and editing experience, including the complete profile-edit page.
- Implemented the friends-list interactions and compact profile previews shown without leaving the current page.
- Contributed to private messaging and added the green online indicator and red unread-message indicator in the friends list.
- Added the ability to invite a friend to a Watch Room through a private message _(Watch Room and general chat were implemented with `@jfranc` & `@aurgeorg`)_.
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

## Léo (`lfiorell`) — Technical Lead & Architect / Developer

Contributions to **IV.1 Web (Frameworks, Real-Time WebSockets, ORM, SSR)** and **IV.4 Artificial Intelligence**:

- **System Architecture & Infrastructure:** Designed the overall client-server architecture (HTTPS/WSS reverse proxy, SvelteKit 5 SSR/client routing, Rust backend, Protocol Buffers serialization) and configured the Docker / Docker Compose multi-service deployment.
- **Rust Backend & Real-Time WebSockets:** Built the core backend services and persistent WebSocket (`WSS`) layer handling real-time chat delivery, room presence, and synchronized playback state with graceful reconnection and disconnect cleanup.
- **Database Modeling & ORM Integration:** Designed the relational schema (`./docs/db/db.dbml`) and implemented type-safe ORM models and versioned migrations for users, friendships, messages, and media catalog data.
- **Server-Side Rendering (SSR) & Core Flows:** Implemented SvelteKit server-side data loading (`+page.server.ts` / `+layout.server.ts`) for session state and initial catalog hydration, and contributed to authentication and catalog API integration.
- **ML Recommendation System & Data Portability:** Built the machine learning recommendation service based on user watch history and catalog interactions, as well as structured data export/import endpoints (`JSON`, `CSV`) with schema validation.

---

## Julien (`jfranc`) — Product Owner (PO) / Developer

Contributions to **IV.1 Web (Frameworks, Real-Time WebSockets, User Interaction)**:

- **Watch Room & Room Chat UI:** Built the collaborative Watch Room interface in SvelteKit, including sliding panel transitions and live room chat bar controls (in collaboration with `@aurgeorg`).
- **Catalog Discovery (Search Bar & Carousel):** Implemented the movie catalog search bar and interactive media carousel components for browsing and finding films across the platform.
- **Frontend Architecture & Tooling:** Structured the SvelteKit + Vite + Bun frontend environment, typography/UI styling, and Protocol Buffers (`buf`) integration for typed client-server messaging.
- **Repository & Integration Workflow:** Managed feature branch integration, upstream `main` merges, and cross-team code reviews.

---

### Project Management & Workflow

- **Communication:** Discord for daily coordination, quick syncs, and sharing blockers.
- **Task Tracking:** GitHub Issues and GitHub Projects (Kanban board) to organize tasks, track progress, and verify module requirements.
- **Code Quality & Integration:** Feature branches merged via Pull Requests with peer code reviews, automated Playwright cross-browser checks (`chromium`, `firefox`, `webkit`), and HTTPS/console verification.

---

## 3. Technical Stack & Architecture

| Layer              | Technology                                   | Purpose                                                                         |
| :----------------- | :------------------------------------------- | :------------------------------------------------------------------------------ |
| **Frontend**       | SvelteKit 5, TypeScript, Paraglide, CSS/SCSS | Responsive UI, routing, client state, i18n, structured data exchange (Protobuf) |
| **Backend**        | Rust, SvelteKit server routes                | API, business logic, real-time WebSockets / gRPC                                |
| **Database**       | PostgreSQL                                   | Persistent storage (users, friends, messages, media)                            |
| **Infrastructure** | Docker, Docker Compose                       | Single-command deployment, HTTPS reverse proxy                                  |

### Technical Justifications

- **SvelteKit 5 & TypeScript:** Chosen for strong static typing, reactive UI state, and clean routing across pages, watch rooms, and profiles.
- **Paraglide:** Selected to enforce type-safe translation keys across multiple languages while keeping UI copy maintainable.
- **Rust & WebSockets / Protobuf:** Used for fast backend processing, low-latency real-time events in chat and watch rooms, and structured message payloads.
- **Docker, Docker Compose & Reverse Proxy:** Ensures reproducible local and evaluation runs via `make` (Docker Compose) with centralized routing and HTTPS termination on non-privileged ports.

---

## 4. Architecture Overview

The client browser communicates over HTTPS/WSS with the reverse proxy, which routes web traffic to the **SvelteKit 5** frontend (handling SSR and client-side rendering) and API/WebSocket traffic to the **Rust** backend. Structured messages between client and server are serialized using **Protocol Buffers (Protobuf)**, while persistent application data is stored in the relational database through the ORM layer.

- **Interactive Repository Diagram:** [View on GitDiagram](https://gitdiagram.com/cliftontoaster-reid/ft_transcendence)

### Database Schema

[Link to database schema](./docs/db/db.dbml)

---

## 5. Modules & Points Breakdown

- **Major module:** `2 points`
- **Minor module:** `1 point`
- **Minimum required:** `14 points`
- **Total achieved:** `16 points` _(5 Majors + 6 Minors)_

| Category                         | Module                                                             | Type  |   Points   | Login(s)                                  |
| :------------------------------- | :----------------------------------------------------------------- | :---: | :--------: | :---------------------------------------- |
| **IV.1 Web**                     | Use a framework for both frontend and backend                      | Major |     2      | `lfiorell`, `aurgeorg`, `jfranc`, `bozil` |
| **IV.1 Web**                     | Implement real-time features using WebSockets                      | Major |     2      | `lfiorell`                                |
| **IV.1 Web**                     | Allow users to interact with other users (chat, profiles, friends) | Major |     2      | `lfiorell`, `aurgeorg`, `jfranc`, `bozil` |
| **IV.1 Web**                     | Use an ORM for the database                                        | Minor |     1      | `lfiorell`                                |
| **IV.1 Web**                     | Server-Side Rendering (SSR)                                        | Minor |     1      | `lfiorell`                                |
| **IV.1 Web**                     | Support for multiple languages (at least 3 languages)              | Minor |     1      | `aurgeorg`                                |
| **IV.1 Web**                     | Support for additional browsers                                    | Minor |     1      | `aurgeorg`                                |
| **IV.2 User Management**         | Standard user management and authentication                        | Major |     2      | `bozil`                                   |
| **IV.2 User Management**         | Remote authentication with OAuth 2.0                               | Minor |     1      | `bozil`                                   |
| **IV.4 Artificial Intelligence** | Recommendation system using machine learning                       | Major |     2      | `lfiorell`                                |
| **TOTAL**                        |                                                                    |       | **16 pts** |                                           |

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
make all

```

[Open website here: https://localhost:4443](https://localhost:4443).

---

## 7. Features List

| Feature                            | Description                                                                                                   | Owner(s)                         |
| :--------------------------------- | :------------------------------------------------------------------------------------------------------------ | :------------------------------- |
| **User Authentication & Profiles** | User registration, secure login, session management, and customizable user profiles with avatars.             | `bozil`, `lfiorell`              |
| **Contacts & Social System**       | Search users, send/accept friend requests, view online status, and share movie recommendations with contacts. | `bozil`                          |
| **Collaborative Watch Rooms**      | Join synchronized watch rooms with real-time playback and live room chat.                                     | `jfranc`, `aurgeorg`             |
| **Real-Time Chat**                 | Instant messaging inside watch rooms and direct messages between connected users via WebSockets.              | `jfranc`, `aurgeorg`, `lfiorell` |
| **Movie Catalog & Search**         | Browse available films via interactive carousels, view movie details, and search titles across the platform.  | `jfranc`, `lfiorell`             |
| **Internationalization (i18n)**    | Full multi-language interface support (English, French, Spanish) powered by Paraglide.                        | `aurgeorg`                       |
| **Legal & Privacy Pages**          | Accessible Privacy Policy and Terms of Service pages integrated into the platform.                            | `aurgeorg`                       |

## 8. Resources

### Documentation & References

- [SvelteKit Documentation](https://svelte.dev/docs/kit)
- [Paraglide JS (i18n)](https://inlang.com/m/gerre34r/library-inlang-paraglideJs)
- [Rust Book](https://doc.rust-lang.org/book/)
- [Rust link] https://rustlink.io/home
- [Playwright Documentation](https://playwright.dev/docs/intro)

GitHub Copilot: Used for automated code reviews, identifying potential bugs, and suggesting refactoring improvements across pull requests.

## Running (Docker)

```sh
make all        # certs + build + up (https://localhost:4443)
# or step by step:
make env        # create example/.env from example/.env.example
make certs      # generate self-signed certs in example/certs (host openssl)
make pull       # pull postgres/redis/ollama/nginx images
make build      # build local service images
make up         # start the stack
```

Useful: `make logs`, `make ps`, `make down`. The stack listens on non-privileged ports (`HTTP_PORT=8080`, `HTTPS_PORT=4443` by default; set in `example/.env`). Nginx uses a static config (`example/nginx/default.conf.template`) with no Docker socket access. The TLS cert is generated on the host; trust/accept the self-signed cert in your browser for `https://localhost:4443`.
