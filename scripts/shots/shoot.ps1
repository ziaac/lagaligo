# Screenshots of the running local app, taken by a real browser in Docker (Playwright), for a visual check.
# Needs the stack to run (docker compose up -d) on http://localhost:3000. Output: scripts/shots/out (ignored by git).
# Usage: powershell -File scripts/shots/shoot.ps1
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$out = Join-Path $here "out"
New-Item -ItemType Directory -Force $out | Out-Null
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e SELF_TEST_WRONG_LANG `
    -e BASE `
    -e SUBMIT_FEEDBACK `
    -v "${here}:/work" -v "${out}:/out" -v "${here}\..\..\codes\frontend\app\i18n:/i18n:ro" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/shoot.mjs . && node shoot.mjs"
if ($LASTEXITCODE -ne 0) { throw "screenshots failed (exit $LASTEXITCODE)" }
