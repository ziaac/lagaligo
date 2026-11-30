# Real-browser check of the manuscript viewer: keyboard, touch, selection, menus, report action, text switch.
# Nothing is stored. Needs the stack (docker compose up -d), or BASE=https://lagaligo.zia.ac for production.
# Usage: powershell -File scripts/shots/viewer-check.ps1
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$root = Join-Path $here "..\.."
$out = Join-Path $here "out"
New-Item -ItemType Directory -Force $out | Out-Null
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e BASE `
    -v "${here}:/work" -v "${out}:/out" -v "${root}\codes\frontend\app\i18n:/i18n:ro" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/viewer-check.mjs . && node viewer-check.mjs"
if ($LASTEXITCODE -ne 0) { throw "viewer check failed (exit $LASTEXITCODE)" }
