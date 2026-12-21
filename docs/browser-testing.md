# Cross-Browser Test Results

- **Run date:** 2026-12-16
- **Environment:** macOS 15.7.5, Playwright 1.65.1
- **Browsers:** Chrome, Firefox, and Playwright WebKit (not native Safari)
- **Result:** 63/63 tests passed across the three browser projects.

| Area | Checks performed | Result |
| :--- | :--- | :---: |
| Pages and navigation | Public pages, color search, language selector, and mobile menu | Passed |
| Authentication and profiles | Registration validation, mocked login error, and protected routes | Passed |
| Chat and contacts | Emoji insertion and adding/removing a friend with mocked API responses | Passed |
| Watch room | Room URL, video/fullscreen controls, and contacts sidebar toggle | Passed |

Some API responses are mocked, so this run does not verify live authentication, saved backend data,
or synchronization between real watch-room clients.

The recommendation service was unavailable at `127.0.0.1:50053`; its functionality was not tested.

## How to run the tests

From the repository's `svelte/` directory:

```bash
bun install
bun run test:e2e
```

`test:e2e` uses the system Chrome and does not download additional browsers. To run the full
Chromium, Firefox, and WebKit matrix (requires enough disk space for browser downloads):

```bash
bun run test:e2e:all
```

Via Playwright editor

```bash
bunx playwright test --ui
```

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
