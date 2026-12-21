# Playwright Browser Testing

## Latest verified run

- **Run date:** 2026-12-21
- **Environment:** Linux, Bun 1.4.4, Playwright 1.66.1, system Chrome
- **Result:** 21/21 tests passed with `bun run test:e2e`.

The full cross-browser matrix was previously run on macOS 15.7.5 with Playwright 1.65.1 on
2026-12-16: 63/63 tests passed across Chrome, Firefox, and Playwright WebKit (not native Safari).
The full matrix was not rerun in the latest Linux environment because browser downloads exceeded
the available disk space.

| Area | Checks performed | Result |
| :--- | :--- | :---: |
| Pages and navigation | Public pages, catalog search, language selector, and mobile menu | Passed |
| Authentication and profiles | Registration validation, mocked login error, and protected routes | Passed |
| Chat and contacts | Emoji insertion and adding/removing a friend with mocked API responses | Passed |
| Watch room | Room URL, video/fullscreen controls, and contacts sidebar toggle | Passed |

The E2E server uses mocked backends. These tests do not verify live authentication, saved backend
data, real media streaming, or synchronization between real watch-room clients.

The recommendation service was unavailable at `127.0.0.1:50053`; its functionality was not tested.

## How to run the tests

From the repository's `svelte/` directory (Docker must be available for protobuf generation):

```bash
bun install
bun run test:e2e
```

`test:e2e` uses the system Chrome and does not download browsers. Playwright starts its own preview
server on port `4173` with mocked backends; it does not test the Docker site started by `make all`.
Buf generation runs through the existing `bufbuild/buf` Docker image, so no host Buf installation is
needed.

To run all configured browser projects, including Playwright Chromium, Firefox, WebKit, and system
Chrome (requires enough disk space for browser downloads):

```bash
bun run test:e2e:all
```

Via Playwright editor

```bash
bunx playwright test --ui --project=Chrome
```

Remove `--project=Chrome` in the UI command to run every configured browser project.

The E2E scripts run the `*.e2e.ts` / `*.e2e.js` tests. To list the scenarios and browser projects
without executing them:

```bash
bunx playwright test --list
```

To generate and open an HTML report:

```bash
bunx playwright test --reporter=html
bunx playwright show-report
```

Browser projects are configured in [`playwright.config.ts`](../svelte/playwright.config.ts) and
the corresponding browser installation is configured in
[`.github/workflows/test.yml`](../.github/workflows/test.yml).
