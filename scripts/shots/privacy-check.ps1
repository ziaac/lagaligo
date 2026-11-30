# Checks that the Privacy page matches the fields that the feedback form really sends (a real browser in Docker).
# Nothing is stored: the request of the form is answered in the browser. Set BASE for another address.
# Usage: powershell -File scripts/shots/privacy-check.ps1   (BASE=https://lagaligo.zia.ac for production)
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$root = Join-Path $here "..\.."
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e BASE `
    -v "${here}:/work" -v "${root}\codes\frontend\app\i18n:/i18n:ro" -v "${root}\codes\backend\migrations:/migrations:ro" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/privacy-check.mjs . && node privacy-check.mjs"
if ($LASTEXITCODE -ne 0) { throw "privacy check failed (exit $LASTEXITCODE)" }
