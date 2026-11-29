# La Galigo Reborn

Learn to read Lontara (the Bugis script) with one page of the Leiden manuscript NBG-Boeg 188. Hackathon: Kiroween 2026, category Resurrection.

Status: skeleton. A frontend (English and Indonesian), a Rust backend with `GET /api/health` that reads PostgreSQL, and local Docker Compose. Reading features are not built yet.

## Run locally

Needs Docker only. Rust and Node run inside containers.

```
copy .env.example .env
docker compose up --build
```

Open http://localhost:3000. Health: http://localhost:3000/api/health

## Test

```
powershell -File scripts/test.ps1
```

Single services: `docker compose --profile tools run --rm --build engine-test` (also `backend-test`, `frontend-test`).

Longer property-based search: `docker compose --profile tools run --rm -e LAGALIGO_PBT_CASES=5000 engine-test cargo test --locked -p lagaligo-engine --test properties`.

## Layout

`codes/engine` pure Rust library. `codes/backend` Rust service. `codes/frontend` React Router app. `resources/` prepared materials. `docs/` documents. `.kiro/` steering and specs.

## Disclosure

The prepared materials in `resources/` (lexicon, letter table, audio, glyphs) were produced before the app was built, outside Kiro, with another coding assistant. A Code Assistant was used for development acceleration and debugging.

## License

MIT