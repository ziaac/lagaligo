# Checks of the sound of the syllables in a real browser. Usage:
#   $env:TAG='sound'; $env:BASE='https://lagaligo.zia.ac'; powershell -File scripts/shots/sound-check.ps1
# Output: scripts/shots/out/<TAG>-<page>-<lang>-<width>.png (ignored by git).
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$out = Join-Path $here "out"
New-Item -ItemType Directory -Force $out | Out-Null
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e BASE -e TAG `
    -v "${here}:/work" -v "${out}:/out" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/sound-check.mjs . && node sound-check.mjs"
if ($LASTEXITCODE -ne 0) { throw "sound checks failed (exit $LASTEXITCODE)" }





