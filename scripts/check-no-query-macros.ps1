# Fails if the compile-time checked sqlx macros are used. They need a database at build time.
$root = Split-Path -Parent $PSScriptRoot
$hits = Get-ChildItem -Path (Join-Path $root "codes") -Recurse -Filter *.rs |
    Select-String -Pattern '\bsqlx::query(_as|_scalar|_file)?!|\bquery(_as|_scalar)?!\s*\(' 
if ($hits) {
    $hits | ForEach-Object { Write-Host "$($_.Path):$($_.LineNumber): $($_.Line.Trim())" }
    throw "Compile-time checked sqlx macros found. Use runtime queries with bind()."
}
Write-Host "No compile-time sqlx query macros found."