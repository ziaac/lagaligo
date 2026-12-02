# Screenshots of the menu of one word of the manuscript. Usage:
#   $env:TAG='menu'; $env:BASE='https://lagaligo.zia.ac'; powershell -File scripts/shots/menu-shot.ps1
# Output: scripts/shots/out/<TAG>-<lang>[-tier|-order|-sound].png (ignored by git).
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$out = Join-Path $here "out"
New-Item -ItemType Directory -Force $out | Out-Null
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e BASE -e TAG `
    -v "${here}:/work" -v "${out}:/out" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/menu-shot.mjs . && node menu-shot.mjs"
if ($LASTEXITCODE -ne 0) { throw "menu shots failed (exit $LASTEXITCODE)" }





