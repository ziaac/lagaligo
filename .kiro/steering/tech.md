# Technology and infrastructure

These choices are fixed. Do not replace them without a strong reason, and do not create new accounts or services.

## Stack

| Part | Choice | Notes |
|---|---|---|
| Orthography engine | Rust library crate in `codes/engine` | Pure. No I/O, no network, no database, no clock, no randomness. Same input gives same output. |
| Backend ("backrust") | Rust service in `codes/backend` | Thin HTTP layer over the engine. Reads PostgreSQL. API served under `/api`. |
| Frontend ("frontrouter") | React Router (framework mode, server rendered) in `codes/frontend` | No WASM. The frontend calls the backend API. |
| Database ("dbpg") | PostgreSQL | Holds the lexicon only. |
| Hosting | Dokploy, project "lagaligo", domain `lagaligo.zia.ac`, HTTPS | Builds from `github.com/ziaac/lagaligo` (public, MIT). Each service has its own multi-stage Dockerfile with dependency caching. |

## Local development

- Docker and Docker Compose are installed. Rust is NOT installed on the host. Build and test Rust inside Docker.
- Node is NOT taken from the host. Use a Node LTS image in Docker.
- `docker-compose.yml` runs frontend, backend and a LOCAL PostgreSQL. It never uses the Dokploy `dbpg`.
- `.env.example` is committed. The real `.env` is ignored by git and by `.dockerignore`.
- Short commands to run tests live in the repo README and in `scripts/` (for example `scripts/test.ps1`).

## Secrets

- Production `DATABASE_URL` and similar values exist only as environment variables in Dokploy.
- Never store them in the repo. Never ask the user for the values. Never read or print anything in `credentials/`.
- No secrets in command lines, remote URLs, build args, or files that go into an image.

## Database access rules

- All SQL is built by the app from typed values. The model never writes SQL.
- Use runtime queries (`sqlx::query` with bind parameters). Do NOT use compile-time checked macros (`query!`, `query_as!`) because they need a live database during the Docker build, which Dokploy does not provide. Embedding migration files with `sqlx::migrate!` is fine because it does not connect to a database at build time.
- The lexicon import is idempotent and safe to run again (see the engine spec design).

## Versions

- Use the latest stable release of every major framework and tool. No beta, no canary, no old version that happens to work.
- Before choosing any version, look it up on the official source (crates.io, npm, the Docker official image tags, the project release page). Do not use memory.
- Pin exact versions in lock files and Dockerfiles (`=x.y.z` in Cargo, exact versions in `package.json`, a specific image tag or digest). No open ranges, no `latest`.
- If the newest version cannot be used for a real reason, write the reason next to the pin.
- Record each verified version and its source and date in `docs/versions.md`.

## Build, test, deploy order

- Test, then build, then deploy. Never reverse it.
- Building and deploying are different things. A `:latest` tag is not proof of the newest code.
- After a deploy, prove the new code is the code that runs: for the API, check a new value in the health or OpenAPI output; for the frontend, find a new string in the served bundle. Check both services.

## Testing

- Rust: unit tests, plus property-based tests with `proptest` for the engine (see the spec design for the properties).
- A lexicon comparison test reports mismatches. It does not hide them.
- Frontend: a test that every translation key exists in both `en` and `id`.
- Tests that need a database run against the local compose PostgreSQL, never against `dbpg`.
