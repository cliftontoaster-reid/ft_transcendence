# sv

Everything you need to build a Svelte project, powered by [`sv`](https://github.com/sveltejs/cli).

## Creating a project

If you're seeing this, you've probably already done this step. Congrats!

```sh
# create a new project
npx sv create my-app
```

To recreate this project with the same configuration:

```sh
# recreate this project
bun x sv@0.17.0 create --template minimal --types ts --add prettier eslint vitest="usages:unit,component" playwright sveltekit-adapter="adapter:node" paraglide="languageTags:en, fr+demo:no" --install bun svelte
```

## Developing

Install dependencies with Bun and make sure the Buf CLI is available on your `PATH`.
The development and build scripts generate the Protobuf sources using the repository's
`buf.gen.yaml` configuration.

```sh
bun install
bun run dev
```

### Discord authentication in development

Start the services from `example/` with `docker compose up --build`. In Discord's
application settings, register `http://localhost:8000/auth/callback` as the redirect URI.
The checked-in `example/oidc.toml` redirects successful logins to the Docker app at
`http://localhost:3000/`. When using the Svelte dev server instead, set
`PUBLIC_APP_URL=http://localhost:5173/` in `example/.env` and change
`post_login_redirect` in `example/oidc.toml` to `http://localhost:5173/`.
For a deployed web app, set `ORIGIN` to its public origin (including `https://` when applicable).

## User interaction

After signing in, use the chat sidebar to add friends by username, open their
profiles, or start a direct conversation. Friend relationships are stored by
the user service; chat messages are currently held in memory by the chat service
and are cleared when it restarts. When changing the web app's origin, update
`CHAT_ALLOWED_ORIGINS` and `PUBLIC_CHAT_URL` for the chat and web services.

## Building

To create a production version of your app:

```sh
bun run build
```

You can preview the production build with `npm run preview`.

> To deploy your app, you may need to install an [adapter](https://svelte.dev/docs/kit/adapters) for your target environment.
