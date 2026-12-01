# Validates resources/manuscript/vol1/ (every page of the index) with the same validator that the backend runs at start.
# Prints every problem and warning. Exit code 0 means no error. Needs Docker.
# Usage: powershell -File scripts/validate-manuscript.ps1
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not (Test-Path .env)) { throw ".env is missing. Copy .env.example to .env first." }
docker compose --profile tools run --rm --build manuscript-validate
exit $LASTEXITCODE
