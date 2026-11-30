# Sends ONE test entry through the real feedback form (release check 10.4). The entry is stored: delete it afterwards.
# Usage: $env:BASE='https://lagaligo.zia.ac'; powershell -File scripts/shots/submit-test-entry.ps1
$ErrorActionPreference = "Stop"
$here = $PSScriptRoot
$version = "1.65.1"
docker run --rm --add-host=host.docker.internal:host-gateway `
    -e BASE -e TEST_MESSAGE `
    -v "${here}:/work" -w /tmp `
    mcr.microsoft.com/playwright:v$version-noble `
    bash -c "npm init -y >/dev/null && npm i playwright@$version >/dev/null 2>&1 && cp /work/submit-test-entry.mjs . && node submit-test-entry.mjs"
if ($LASTEXITCODE -ne 0) { throw "test entry failed (exit $LASTEXITCODE)" }
