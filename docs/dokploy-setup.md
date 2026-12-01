# Dokploy setup (Task 1.9)

The owner does these steps in the Dokploy UI. Values for secrets are typed in Dokploy only. They are never sent to the agent or committed.

Project: `lagaligo`. Repository: `https://github.com/ziaac/lagaligo`, branch `main`.

## 1. dbpg (PostgreSQL)

1. Create a PostgreSQL database service named `dbpg`.
2. Use image `postgres:19.0-alpine3.24` if Dokploy lets you choose, otherwise the newest it offers. Note the version.
3. Deploy it. Open the page of `dbpg` and copy the internal connection details (host, port, user, password, database name). They are used only in step 2.

## 2. backrust (backend)

| Field | Value |
|---|---|
| Type | Application, provider Git (GitHub, public repo) |
| Build type | Dockerfile |
| Dockerfile path | `codes/backend/Dockerfile` |
| Docker context path | `.` |
| Docker build stage | `runtime` |
| Domain | none (internal only) |

Environment (Environment tab):

- `DATABASE_URL`: `postgres://USER:PASSWORD@INTERNAL_HOST:5432/DBNAME`, built from the details of `dbpg`. Typed in Dokploy only.
- `PORT`: `8080`

- `FEEDBACK_HASH_SECRET`: a long random value (at least 32 characters) that you create yourself. Key of the address hash of the feedback rate limit. Typed in Dokploy only. If it is missing, the backend logs "FEEDBACK_HASH_SECRET is not set" and uses a random key per start (the limits then reset at every restart).
- `TRUST_CLIENT_ADDR`: `true`. The backend then reads the client address from the header `x-client-addr` that the frontend proxy sets from the last `X-Forwarded-For` entry (the address Traefik saw). This is safe only while `backrust` has no domain and no published port, so that only `frontrouter` can reach it. Without it, every visitor shares one rate limit (the address of the frontend container).

No build argument is needed. `build_id` in `/api/health` is the short commit SHA, read from the `.git` data that Dokploy keeps in the build context (it clones with `git clone --depth 1`). A `BUILD_ID` set in Build Time Arguments is no longer required. Remove it if it is still there. If you leave a value there, it overrides the commit read from `.git`.

Changes to build arguments or environment variables only take effect after a full rebuild (Deploy), not after Reload.

Watch Paths (Provider tab, trigger On Push). The runtime image of `backrust` contains more than `codes/`, so the watch paths must list every file that `codes/backend/Dockerfile` copies into it:

- `codes/backend/**`
- `codes/engine/**`
- `Cargo.toml`
- `Cargo.lock`
- `resources/lexicon/**`
- `resources/manuscript/**` (the 184 pages of volume 1 and their scans, `resources/manuscript/vol1/`)
- `resources/lontara-letters/**` (the 138 syllable clips and their manifest, for the letters and sounds page)

With only the first two, a commit that changes only the page file or the lexicon is not deployed (seen on 2026-11-30: commit `9162191` changed only `resources/` and production kept the old boxes until a manual Deploy). Since 2026-12-02 the runtime image also holds `resources/lontara-letters/audio/` and `audio_manifest.csv`, so `resources/lontara-letters/**` is needed too. For `frontrouter` the Dockerfile copies only `codes/frontend/`, so `codes/frontend/**` is enough.

Then deploy. The container runs migrations on start, then listens on 8080.

## 3. frontrouter (frontend)

| Field | Value |
|---|---|
| Type | Application, provider Git (GitHub, public repo) |
| Build type | Dockerfile |
| Dockerfile path | `codes/frontend/Dockerfile` |
| Docker context path | `.` |
| Docker build stage | `runtime` |
| Domain | `lagaligo.zia.ac`, container port `3000`, HTTPS on, certificate provider Let's Encrypt |

Environment:

- `BACKEND_URL`: `http://INTERNAL_HOST_OF_BACKRUST:8080`
- `PORT`: `3000`

The internal host name of `backrust` is shown by Dokploy for the application (its app name on the Dokploy network). It has not been verified from documentation, so read it from the UI and tell the agent what you found.

DNS: an A record for `lagaligo.zia.ac` pointing to the Dokploy server must exist before the certificate can be issued.

## 4. Proof (Task 1.10), done by the agent after you say the deploy finished

1. `https://lagaligo.zia.ac/en` loads with a valid certificate.
2. `https://lagaligo.zia.ac/api/health` returns `status: ok` and `build_id` equal to the pushed commit.
3. The served page and bundle contain the expected strings (both languages).
4. Both services were checked, not only one.