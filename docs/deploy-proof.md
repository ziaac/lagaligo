# Deploy proof (Task 1.10)

Status: NOT PASSED. The site is live, but the running backend cannot yet be tied to a commit.

## Checked on 2026-11-29 against https://lagaligo.zia.ac

| Check | Result |
|---|---|
| HTTPS certificate | Valid. Issuer Let's Encrypt (CN=YR1), subject CN=lagaligo.zia.ac, SAN lagaligo.zia.ac, valid 2026-11-30 to 2027-02-28, chain builds, TLS 1.3. |
| HTTP | `http://lagaligo.zia.ac/en` answers 308 to `https://lagaligo.zia.ac/en`. |
| Frontend routes | `/en` 200 with `<html lang="en">`. `/id` 200 with `<html lang="id">`. `/fr` 404. `/` 302 to `/en`. |
| Frontend bundle | `/assets/i18n-*.js` contains the strings of both languages: "Learn to read Lontara", "Belajar membaca Lontara", "Service status", "Status layanan", "All services respond", "Semua layanan menjawab", and the key added after the first build ("Jejak halaman", from `nav.breadcrumb`). |
| Backend through the frontend proxy | `GET /api/health` returns 200 `{"status":"ok","service_version":"0.1.0","engine_version":"0.1.0","build_id":"dev","schema_version":"1","db":"ok"}`. This proves `BACKEND_URL` works and the database is reachable. |
| build_id equals the deployed commit | FAILED. The backend reports `dev`. |

## Why build_id was `dev`

The Dockerfile declares `ARG BUILD_ID` in the `runtime` stage, which is the stage Dokploy builds (`--target runtime`). Dokploy passes the Build Time Arguments as `--build-arg KEY=VALUE` (Dokploy source, `docker-file.ts`). The value was not applied: the result was `dev` (the old default), not an empty string, so the argument never reached `docker build`. The most likely cause is a value that was not saved, or saved without a full rebuild (Reload restarts the container but does not rebuild). This cannot be confirmed from outside Dokploy.

Either way, a value typed by hand per deploy is weak proof. The fix removes the manual step.

## Fix

The backend image now reads the commit from `.git/HEAD` and the ref it points to. Dokploy clones with `git clone --branch <branch> --depth 1` into the application folder and keeps `.git` (Dokploy source, `git.ts` and `github.ts`). `.dockerignore` lets only `.git/HEAD`, `.git/refs` and `.git/packed-refs` into the build context. `codes/backend/build-id.sh` writes the short SHA to `/app/build_id` in a small separate stage, and the backend reports it. A `BUILD_ID` environment variable still overrides it.

Local proof with a Dokploy-like build (shallow clone, `docker build --target runtime`, no build arguments):

- Commit `83ec656d`: the build log prints `build id: 83ec656`, and `/app/build_id` in the image contains `83ec656`.
- `docker compose up` then `GET /api/health` returns `"build_id":"83ec656"`.

Not yet proven: that the Dokploy build context really contains `.git`. This is expected from the Dokploy source, and is checked by the next deploy: `build_id` must equal the pushed commit.

## Still open

- Push the fix and redeploy `backrust` with a full rebuild (Deploy, not Reload).
- Then `build_id` from `https://lagaligo.zia.ac/api/health` must equal the pushed commit. Record it here.
- The frontend has no commit marker. Its freshness was checked only by strings in the bundle. A commit marker for the frontend is proposed, not built.
