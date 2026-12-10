# BCV API — Laravel for Rust

BCV API is a Laravel for Rust application that exposes the official BCV exchange rates (USD, EUR, CNY, TRY, RUB) and an admin panel for API keys, users, and rate status.

## Stack

- Rust 1.99 + Laravel for Rust 0.1 (`laravel-rust 0.1.6`)
- PostgreSQL 19
- Valkey 9 for sessions, cache, locks, and queues
- MiniJinja templates + Tailwind CSS 4 + Vite + Alpine.js
- Nginx
- Docker Compose for local development only

## Project Layout

- `src/app.rs` — application configuration, migrations, auth, commands, and routes.
- `src/routes/` — web and API route definitions.
- `src/http/handlers/` — handlers by resource (`admin`, `rates`, `public`).
- `src/http/middleware/` — API key, active-user, and activity-causer middleware.
- `src/models/` — models, policies, and factories.
- `src/activity/` — activity log recording and per-model labels.
- `src/listeners/` — model event listeners that write the activity log.
- `src/bcv/` — BCV client, parser, repository, and sync.
- `src/jobs/` — queued jobs (`SyncRates`).
- `src/console/` — console commands and the scheduler.
- `src/config/` — typed configuration sections.
- `database/migrations/` — migrations.
- `resources/views/` — MiniJinja templates.
- `resources/css/app.css` — Tailwind theme and component classes.
- `resources/js/app.ts` — Alpine bootstrap.
- `tests/` — feature and parser tests.
- `public/` — static assets such as the logo and favicon.

## Commands

All backend commands run in Docker:

```sh
make up
make migrate
docker compose exec -T app cargo test
docker compose exec -T app cargo test <filter>
docker compose exec -T app cargo fmt
docker compose exec -T app cargo clippy --all-targets -- -D warnings
docker compose exec -T vite npm run check
docker compose exec -T vite npm run build
```

Do not run `cargo test` on the host: the tests need the containerized PostgreSQL and test setup.

Useful application commands:

- `make check` — TypeScript typecheck through the Vite container.
- `make assets` — production asset build.
- `make admin`
- `make key-create ARGS='...'`
- `make fetch` / `make fetch ARGS='--queued'`
- `make worker-logs`
- `make valkey-shell`
- `make clean-dry-run` / `make clean` — inspect or clean Cargo artifacts.
- `make clean-cache` — stop the stack, remove the Cargo target and registry volumes, and restart.

## Development Loop

`make up` replaces the framework's `laravel dev` in this Docker-based setup. The `app` and `worker` services run under `cargo watch`, so Rust changes rebuild and restart them automatically. The `scheduler` does not watch; restart it with `make restart` after changing `src/console/mod.rs` or other scheduler code.

## Build Artifacts

Cargo artifacts live in the `bcv-api_cargo-target` Docker volume. Use `make clean-dry-run` to preview what would be removed and `make clean` to remove the workspace's compiled artifacts while keeping the stack running. `make clean-cache` removes both the target volume and the `bcv-api_cargo-registry` cache, then rebuilds on the next start.

## Verification

Before finishing a change:

1. `docker compose exec -T app cargo fmt`
2. `docker compose exec -T app cargo clippy --all-targets -- -D warnings`
3. `docker compose exec -T app cargo test`
4. `docker compose exec -T vite npm run check`
5. `docker compose exec -T vite npm run build`
6. Smoke the affected routes (`/`, `/admin/login`, `/admin`, `/api/v1/rates`).

## Conventions

- The UI is in Spanish. Keep user-facing copy, validation messages, and flash messages in Spanish.
- Use the MONACA palette from `resources/css/app.css`. The logo green is `#00A950` and is exposed as `monaca-logo`; the sidebar, dashboard hero, and avatar use it. Keep white text readable on green backgrounds.
- Use MiniJinja templates and Alpine.js. Do not introduce Inertia or React.
- Confirm destructive actions with the Alpine `confirm` store (`data-confirm-*` on the form plus `@submit.prevent="$store.confirm.ask($el)"`); never use native `confirm()` or `alert()`.
- Keep handlers resource-oriented (`index`, `show`, `create`, `store`, `edit`, `update`, `destroy`) and put admin handlers under `src/http/handlers/admin/`.
- Keep models, their factories, and policies in the same model file.
- Put queued jobs in `src/jobs/`; the scheduler lives in `src/console/mod.rs`. The BCV sync job is `SyncRates` (`bcv.fetch`) and uses the `bcv-sync` cache lock.
- API keys are stored as SHA-256 hashes and use `rates:read` / `rates:refresh` scopes.
- Every model write is recorded in `activity_logs` by listeners under `src/listeners/`; sensitive columns (`password`, `remember_token`, `key_hash`) are redacted.
- All active users are administrators. Protect against self-deactivation/deletion and removing the last active user.
- Sessions, cache, locks, and queues live in Valkey. PostgreSQL keeps application data and `failed_jobs`.
- Tests use `#[laravel::test]`; `src/testing.rs` forces memory sessions/cache and the sync queue, so tests do not need Valkey.
- Do not commit `.env`; update `.env.example` when adding configuration.
- Docker is for local development only. Do not add production Compose files or `prod-*` Make targets.

## Skills

Load the relevant skill from `.agents/skills/`:

- `writing-laravel-rust-apps` — framework docs, structure, handlers, and Rust style.
- `database-and-models` — models, queries, migrations, and factories.
- `validation-and-input` — typed input/query structs and validation rules.
- `auth-and-authorization` — session auth, auth pages, and policies.
- `queues-and-workflows` — jobs, events, listeners, and scheduling.
- `testing-laravel-rust-apps` — feature tests, fakes, and job/schedule tests.
- `upgrading-laravel-rust` — framework upgrades.

`inertia-frontend` is intentionally not included because this project uses MiniJinja.

## Framework Documentation

The `laravel-rust` crate bundles version-matched Markdown docs. Locate them with:

```sh
./.agents/skills/writing-laravel-rust-apps/scripts/docs-path.sh
```

Then read a guide through the app container:

```sh
docker compose exec -T app cat <docs>/documentation.md
```

Always consult the installed docs before using a framework API; do not guess from Laravel PHP or other Rust frameworks.
