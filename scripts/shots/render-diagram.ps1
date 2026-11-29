# Renders assets/architecture.svg to assets/architecture.png in Docker (Playwright, so that the fonts exist).
# Usage: powershell -File scripts/shots/render-diagram.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$version = "1.65.1"
docker run --rm `
    -v "${PSScriptRoot}:/work" -v "${root}\assets:/assets" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/render-svg.mjs . && node render-svg.mjs /assets/architecture.svg /assets/architecture.png 2000"
if ($LASTEXITCODE -ne 0) { throw "rendering failed (exit $LASTEXITCODE)" }
