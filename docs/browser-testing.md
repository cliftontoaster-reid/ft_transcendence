# Playwright Browser Testing

## Latest verified run

- **Run date:** 2026-12-21
- **Environment:** Linux, Bun 1.4.4, Playwright 1.66.1, system Chrome
- **Result:** 21/21 tests passed with `bun run test:e2e`.



## Browser coverage

| Browser target | Playwright project       | Latest recorded result          | Notes                                              |
| :------------- | :----------------------- | :------------------------------ | :------------------------------------------------- |
| Google Chrome  | `Chrome`                 | Linux, 2026-12-21: 21/21 passed | Uses the system Chrome installation.               |
| Firefox        | `Firefox`                | Linux, 2026-12-16: 21/21 passed | Uses Playwright's Firefox browser.                 |
| WebKit         | `WebKit (Safari engine)` | Linux, 2026-12-16: 21/21 passed | Uses Playwright WebKit; this is not native Safari. |


## E2E scenarios

The suite currently contains 21 scenarios. They run against mocked backends and media responses.

| Test title                                                                | What it verifies                                                                                          |
| :------------------------------------------------------------------------ | :-------------------------------------------------------------------------------------------------------- |
| Home page renders                                                         | The home layout is visible.                                                                               |
| Login page renders its form                                               | The login page and its email and password fields are visible.                                             |
| Terms page renders                                                        | The terms page displays its legal-page heading.                                                           |
| Privacy page renders                                                      | The privacy page displays its legal-page heading.                                                         |
| Movies page renders its catalog                                           | The movie title and two catalog cards are displayed.                                                      |
| Color detail page renders                                                 | The red color page shows its title and color preview.                                                     |
| Profile editor rejects unauthenticated access                             | An unauthenticated request to `/profile` receives HTTP 401.                                               |
| Public profile route rejects unauthenticated access                       | An unauthenticated request to `/profile/test-user` receives HTTP 401.                                     |
| Search filters catalog media and opens the selected watch room            | Searching for a movie returns the matching result and opens its watch room.                               |
| Overview information dialog opens and closes                              | The overview dialog appears and closes when its close button is selected.                                 |
| Language menu switches the movie page between English, French and Spanish | The movie-page title changes to the selected language and back to English.                                |
| Mobile navigation opens, navigates and closes                             | At a mobile viewport, the menu opens, navigates home and closes.                                          |
| Home contacts panel matches the chat conversation height responsively     | The contacts panel and chat conversation have matching heights at 768px and 390px widths.                 |
| Home chat composer does not overlap contacts on narrow screens            | At 320px and 390px widths, the input, emoji and send controls fit without overlapping the contacts panel. |
| Movie watch link opens the selected film in a watch room                  | Selecting a movie from the catalog opens a room for that film.                                            |
| Registration validates matching passwords before sending a request        | A registration attempt with different passwords displays a validation error.                              |
| Login displays an authentication error from the auth service              | A mocked HTTP 401 response is shown as a login error.                                                     |
| Emoji picker searches and inserts an emoji into the chat draft            | Searching the emoji picker and selecting a result inserts it into the chat input.                         |
| Friends can be added and removed from the contacts panel                  | Mocked friend requests add a contact and allow an existing contact to be removed.                         |
| Loads the page with a room ID and visible video controls                  | Opening a watch room creates a room ID and displays the video and fullscreen control.                     |
| Hides and restores the contacts sidebar                                   | The watch-room contacts sidebar can be hidden and shown again.                                            |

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

To install Playwright's Chromium, Firefox and WebKit browsers and run all four configured projects
(`Chromium`, `Chrome`, `Firefox` and `WebKit (Safari engine)`):

```bash
bun run test:e2e:all
```

This command requires enough disk space for browser downloads. The `Chrome` project also requires
Google Chrome to be installed on the system; Playwright does not download it for this script.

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
