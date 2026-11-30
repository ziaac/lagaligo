# Real-browser check of the ui-polish spec (home, status dialog, tier icon, lines, type, 390 px).
# Needs the stack (docker compose up -d), or BASE=https://lagaligo.zia.ac for production. Nothing is stored.
# Usage: powershell -File scripts/shots/ui-check.ps1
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
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/ui-check.mjs . && node ui-check.mjs"
if ($LASTEXITCODE -ne 0) { throw "ui check failed (exit $LASTEXITCODE)" }
