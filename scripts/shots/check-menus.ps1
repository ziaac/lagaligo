# Opens the menu of every word of the demo page in a real browser and checks its content (see check-menus.mjs).
# Needs the stack to run (docker compose up -d). Output screenshots go to scripts/shots/out (ignored by git).
# Usage: powershell -File scripts/shots/check-menus.ps1
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$root = Join-Path $here "..\.."
$out = Join-Path $here "out"
New-Item -ItemType Directory -Force $out | Out-Null
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e BASE `
    -v "${here}:/work" -v "${out}:/out" -v "${root}\codes\frontend\app\i18n:/i18n:ro" -v "${root}\resources\manuscript\vol1:/page:ro" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/check-menus.mjs . && node check-menus.mjs"
if ($LASTEXITCODE -ne 0) { throw "menu check failed (exit $LASTEXITCODE)" }
