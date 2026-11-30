# Checks that every passage quoted in docs/disclaimer-sources.md is found, exactly, in its source file.
# Usage: powershell -File scripts/check-disclaimer-sources.ps1   (exit code 1 when a passage is missing)
$ErrorActionPreference = "Stop"
Set-Location (Split-Path -Parent $PSScriptRoot)
$rows = Get-Content docs/disclaimer-sources.md -Encoding UTF8 | Where-Object { $_ -match '^\| `disclaimer\.' }
$missing = 0
$checked = 0
foreach ($row in $rows) {
    $cells = $row.Trim('|').Split('|') | ForEach-Object { $_.Trim() }
    $key = $cells[0].Trim('`')
    $file = $cells[1].Trim('`')
    $passage = ($cells[2..($cells.Count - 1)] -join '|').Trim()
    if ($passage.StartsWith('(')) {
        Write-Host "NOTE  $key : $passage"
        continue
    }
    $checked++
    $text = [System.IO.File]::ReadAllText((Join-Path (Get-Location) $file), [System.Text.Encoding]::UTF8)
    if ($text.Contains($passage)) {
        Write-Host "OK    $key : $file"
    } else {
        Write-Host "MISS  $key : $file : $passage"
        $missing++
    }
}
Write-Host "$checked passages checked, $missing missing."
if ($missing -gt 0) { exit 1 }
