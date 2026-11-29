# Runs the measurement report of the engine against the lexicon, inside Docker, and writes docs/engine-measurements.md.
# Usage: powershell -File scripts/measure.ps1
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not (Test-Path .env)) { throw ".env is missing. Copy .env.example to .env first." }
$env:MEASURE_DATE = (Get-Date -Format "yyyy-MM-dd")
docker compose --profile tools run --rm --build measure
if ($LASTEXITCODE -ne 0) { throw "the measurement failed (exit $LASTEXITCODE)" }