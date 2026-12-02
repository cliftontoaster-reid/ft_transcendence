# ft_transcendence

> *This project has been created as part of the 42 curriculum by [aurgeorg], [bozil], [jfranc], [lfiorell].*

## 1. Description
[A collaborative streaming web platform where users can share a movie catalog with their contacts and join watch rooms to watch films together, chat in real time, and connect via webcam.]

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
| **Frontend** | Svelte / SvelteKit, TypeScript, CSS/SCSS | Responsive UI, routing, client state management |
| **Backend** | [e.g., Rust / SvelteKit server / ...] | API, business logic, real-time WebSockets / gRPC |
| **Database** | [e.g., PostgreSQL / SQLite] | Persistent storage (users, friends, messages, media) |
| **Infrastructure** | Docker / Docker Compose, [Nginx/Caddy] | Single-command deployment, HTTPS reverse proxy |

### Architecture Overview
[Insert architecture diagram or brief explanation of how frontend, backend, WebSockets, database, and HTTPS proxy communicate.]

---

## 4. Modules & Points Breakdown (Target: 14+ Points)

| Category | Module | Type | Points | Status | Owner(s) |
| :--- | :--- | :---: | :---: | :--- | :--- |
| **IV.1 Web** | Use a framework for both frontend and backend (or Frontend framework) | Major / Minor | 2 / 1 | Done | `@login` |
| **IV.1 Web** | Real-time features using WebSockets | Major | 2 | In Progress | `@login` |
| **IV.1 Web** | User interaction (basic chat, profiles, friends) | Major | 2 | In Progress | `@login` |
| **IV.1 Web** | Complete notification system (create, update, delete) | Minor | 1 | In Progress | `@login` |
| **IV.1 Web** | File upload and management system | Minor | 1 | Planned | `@login` |
| **IV.10 Choice** | [Custom Module Name, e.g., Synchronized Watch Room with WebRTC] | Major / Minor | 2 / 1 | In Progress | `@login` |
| **TOTAL** | | | **14+ pts** | | |

### Justification for Modules of Choice *(if applicable)*
- **Module:** [Name of the custom module]
- **Why we chose it:** [Explain the motivation and relevance to the project]
- **Technical challenges:** [e.g., real-time playback synchronization, WebRTC/WebSocket signaling, handling disconnects]
- **Added value:** [How it enhances the user experience]
- **Why it deserves Major (2 pts) / Minor (1 pt):** [Scope, complexity, and completeness]

---

## 5. Installation & Usage

### Prerequisites
- Docker and Docker Compose (or Podman)
- `make` *(optional, if using a Makefile)*

### Setup & Launch
1. Clone the repository:
   ```bash
   git clone <repository-url>
   cd ft_transcendence