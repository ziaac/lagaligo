# Draws the line boxes and word boxes of resources/manuscript/vol1/page-001.json over the page image, for a check by eye.
# Output: scripts/shots/out/overlay-boxes.png (ignored by git). It reads the owner's files and never changes them.
# Usage: powershell -File scripts/shots/overlay-boxes.ps1
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$out = Join-Path $here "out"
New-Item -ItemType Directory -Force $out | Out-Null
$pageDir = Join-Path $here "..\..\resources\manuscript\vol1"
$version = "1.65.1"
docker run --rm `
    -v "${here}:/work" -v "${out}:/out" -v "${pageDir}:/page:ro" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/overlay-boxes.mjs . && node overlay-boxes.mjs"
if ($LASTEXITCODE -ne 0) { throw "overlay failed (exit $LASTEXITCODE)" }
