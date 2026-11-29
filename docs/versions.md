# Verified versions

Checked on 2026-11-29 from official sources. Exact pins are in `Cargo.toml`, `Cargo.lock`, `package.json`, `package-lock.json`, the Dockerfiles, and `docker-compose.yml`.

| Item | Pinned | Source checked | Note |
|---|---|---|---|
| Rust toolchain image | `rust:1.100.0-slim-trixie` | static.rust-lang.org (stable is 1.100.1), Docker Hub tags | The official Docker image for 1.100.1 is not published yet (`docker manifest inspect` fails). 1.100.0 is the newest image that exists. Move to 1.100.1 when the image appears. |
| Runtime base image | `debian:trixie-slim` | Docker Hub | Same Debian release as the build image. |
| cargo-chef | 0.1.78 | crates.io | Installed with `--locked`. |
| axum | 0.8.9 | crates.io | |
| tokio | 1.54.1 | crates.io | |
| sqlx | 0.9.1 | crates.io | Runtime queries only. |
| serde / serde_json | 1.0.229 / 1.0.154 | crates.io | |
| unicode-normalization | 0.1.26 | crates.io, 2026-11-30 | NFC and NFD in the engine. |
| imagesize | 0.15.0 | crates.io, 2026-11-30 | Reads the pixel size from the header of the Page image (manuscript viewer). Newest stable, published 2026-07-09. |
| proptest | 1.12.0 | crates.io, 2026-11-30 | Property-based tests (dev only). Needs Rust 1.88. Used without the default features fork and timeout. |
| tracing / tracing-subscriber | 0.1.44 / 0.3.23 | crates.io | |
| Node image | `node:26.13.1-slim` | nodejs.org/dist/index.json (26.13.1, LTS "Lithium", 2026-11-10) | |
| PostgreSQL image (local) | `postgres:18.7-alpine3.24` | Docker Hub tags | Held on major 18 on purpose: `dbpg` in Dokploy runs 18 (read from the Dokploy UI by the owner). 19.0 is newer. Local and production share one major version. |
| react-router, @react-router/* | 8.5.3 | npm | Template generated with `create-react-router@8.5.3`. |
| react / react-dom | 19.3.1 | npm | |
| vite | 8.4.0 | npm | |
| vitest | 5.1.2 | npm | |
| isbot | 5.2.4 | npm | |
| @types/node, @types/react, @types/react-dom | 26.6.11, 19.3.3, 19.3.0 | npm | |
| typescript | 6.0.3 (latest is 7.0.2) | npm | Held back on purpose: `typescript-eslint` 8.74.0 requires `typescript <6.1.0`. 6.0.3 is the newest 6.0.x. |
| eslint, @eslint/js | 9.39.5 (latest is 10.16.0) | npm | Held back on purpose: `eslint-plugin-react` 7.37.5 supports eslint up to 9.x. npm prints a support warning for 9.x. The plugin supplies the `jsx-no-literals` rule that guards the i18n rule. |
| typescript-eslint | 8.74.0 | npm | |
| eslint-plugin-react | 7.37.5 | npm | |

Read from the Dokploy UI by the owner on 2026-11-29: `dbpg` runs PostgreSQL 18, and the internal host name of `backrust` is `lagaligo-backrust-sq9gtf`.