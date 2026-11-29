# Runs every test inside Docker. Needs Docker and a .env file (copy .env.example).
# Usage: powershell -File scripts/test.ps1
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not (Test-Path .env)) { throw ".env is missing. Copy .env.example to .env first." }

& "$PSScriptRoot/check-no-query-macros.ps1"

foreach ($service in "engine-test", "backend-test", "frontend-test") {
    Write-Host "== $service"
    docker compose --profile tools run --rm --build $service
    if ($LASTEXITCODE -ne 0) { throw "$service failed (exit $LASTEXITCODE)" }
}
Write-Host "All tests passed."