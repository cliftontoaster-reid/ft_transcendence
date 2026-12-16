# Cross-Browser Compatibility Test Report

## Test environment

- **Test date:** 2026-12-13
- **Operating system:** macOS (version not recorded)
- **Playwright:** 1.65.0
- **Browsers:** Google Chrome, Mozilla Firefox, and Playwright WebKit

Playwright WebKit tests the WebKit engine used by Safari; it is not the native Safari
application. Do not describe these results as native Safari tests.

## Automated results

The suite contains **19 scenarios**, each executed in all three browser projects: **57 passed**.

| Area | Chrome | Firefox | Playwright WebKit | Verified |
| :--- | :---: | :---: | :---: | :--- |
| Public pages | Passed | Passed | Passed | Home, login form, terms, privacy, movie catalog, and color detail route render. |
| Protected profiles | Passed | Passed | Passed | `/profile` and `/profile/test-user` return HTTP 401 without a session. |
| Color search and navigation | Passed | Passed | Passed | Searching `red` filters the color cards and opens `/colors/red`. |
| Information dialog | Passed | Passed | Passed | Dialog opens and closes. |
| Language selector | Passed | Passed | Passed | Movie page switches between English, French, and Spanish. |
| Mobile navigation | Passed | Passed | Passed | At 390 × 844, menu opens, navigates to the home page, and closes. |
| Movie watch link | Passed | Passed | Passed | Selecting a movie opens its watch room with the movie and room in the URL. |
| Registration validation | Passed | Passed | Passed | Mismatched passwords show a validation error. |
| Login error handling | Passed | Passed | Passed | A mocked authentication 401 response is displayed to the user. |
| Emoji picker | Passed | Passed | Passed | Search filters emojis and selection inserts one into the chat draft. |
| Friends panel | Passed | Passed | Passed | A friend can be added and removed using mocked API responses. |
| Watch room | Passed | Passed | Passed | A room UUID is generated; video and fullscreen controls render; contacts panel hides and restores. |

These are automated route and interaction checks. Several use mocked API responses and do not
validate successful authentication, persisted server data, or end-to-end communication between
real clients.

## Issues and test adjustments

- No browser-specific application defect was found by these assertions.
- The emoji picker check runs on the home page, where the chat composer is rendered.
- The friend-removal check targets the contact entry itself so it does not mistake the removal
  confirmation message for a contact that is still present.

The adjustments above correct test setup and assertions; they are not reported as application fixes.

## Not covered / limitations

- Native Safari has not been tested; only Playwright WebKit was used.
- The test server uses `http://localhost:4173`; HTTPS and self-signed certificate handling were
  not tested.
- Successful login, registration, OAuth, authenticated profile editing, and avatar uploads were
  not tested.
- Friends and contacts use mocked API responses in the add/remove scenario. Real online status,
  backend persistence, and friend search were not tested.
- The login failure scenario mocks a 401 response; it does not validate the live authentication
  service.
- The emoji test checks the draft only. Chat delivery over WebSocket/WSS was not tested.
- Watch-room checks do not play media or validate autoplay policies, playback, or synchronization
  between clients.
- The responsive check covers the mobile navigation at one viewport; it is not a full visual or
  responsive comparison.
- Notifications and webcam management were removed from the project and are out of scope.

## Environment notes

The recommendation service was unavailable at `127.0.0.1:50053` during the run, producing
`ECONNREFUSED` in the web-server logs. The home page fallback rendered and the related checks
passed; recommendation-service functionality was not tested.

Passing these checks means the listed assertions succeeded in all three configured projects. It
does not establish compatibility for the untested features above or prove the absence of all
browser-specific issues.

## How to run the tests

From the repository's `svelte/` directory:

```bash
bun install
bun run test:e2e
```

The `test:e2e` script installs Chrome, Firefox, and WebKit, then runs the `*.e2e.ts` / `*.e2e.js`
tests. To list the scenarios and browser projects without executing them:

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

## Additional checks for a live demonstration

1. Run the same available flows in native Safari on macOS and record the Safari and macOS versions.
2. With backend services running, manually verify successful authentication, profile changes,
   real contact data, and chat messages.
3. Open the same watch-room URL in two browser clients and verify play, pause, and seek
   synchronization.
4. Record any browser-specific behavior observed, such as autoplay restrictions or certificate
   prompts, only if it was actually encountered.
