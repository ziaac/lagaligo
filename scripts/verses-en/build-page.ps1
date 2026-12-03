# Writes the English file of one page: codes/backend/data/verses-en/<page_id>.verses.en.json.
# The Indonesian text of each verse is read from the running backend (as it is served, tabs already as spaces) and stored
# next to its English, so the backend can refuse a file whose Indonesian no longer matches the edition.
# Usage: powershell -File scripts/verses-en/build-page.ps1 -PageId nbg188-part1-p001 -InFile path\to\page.txt
# The input file is UTF-8: line 1 is the English title, or "-" on a page without a title; then one line per verse, in order.
param(
    [Parameter(Mandatory = $true)][string]$PageId,
    [Parameter(Mandatory = $true)][string]$InFile,
    [string]$Base = "http://localhost:3000",
    [string]$Date = (Get-Date -Format "yyyy-MM-dd")
)
$ErrorActionPreference = "Stop"
function Esc([string]$s) {
    $b = New-Object System.Text.StringBuilder
    foreach ($ch in $s.ToCharArray()) {
        switch ($ch) {
            '"' { [void]$b.Append('\"') }
            '\' { [void]$b.Append('\\') }
            default { if ([int]$ch -lt 32) { [void]$b.Append(('\u{0:x4}' -f [int]$ch)) } else { [void]$b.Append($ch) } }
        }
    }
    '"' + $b.ToString() + '"'
}
$source = (Invoke-RestMethod "$Base/api/manuscript/pages/$([uri]::EscapeDataString($PageId))/verses").verses
$lines = [IO.File]::ReadAllLines((Resolve-Path $InFile), [Text.Encoding]::UTF8) | Where-Object { $_.Trim() -ne "" }
$expected = 1 + @($source.verses).Count
if ($lines.Count -ne $expected) { throw "$PageId : $($lines.Count) lines in $InFile, expected $expected (title line and $(@($source.verses).Count) verses)" }
$dash = [string][char]0x2014
if (($lines -join "`n").Contains($dash)) { throw "$PageId : the English has an em dash" }
$title = $lines[0].Trim()
if ($source.title -and $title -eq "-") { throw "$PageId : the page has a title, but the first line is -" }
if (-not $source.title -and $title -ne "-") { throw "$PageId : the page has no title, the first line must be -" }
$method = "Machine translation into English of the Indonesian translation of the 2017 edition, made with a coding assistant on $Date. Not checked by a person."
$out = New-Object System.Collections.Generic.List[string]
$out.Add("{")
$out.Add('  "format_version": 1,')
$out.Add("  ""page_id"": $(Esc $PageId),")
$out.Add("  ""method"": $(Esc $method),")
if ($source.title) { $out.Add("  ""title"": { ""id"": $(Esc $source.title.id), ""en"": $(Esc $title) },") } else { $out.Add('  "title": null,') }
$out.Add('  "verses": [')
$verses = @($source.verses)
for ($i = 0; $i -lt $verses.Count; $i++) {
    $comma = if ($i -lt $verses.Count - 1) { "," } else { "" }
    $out.Add("    { ""n"": $($verses[$i].n), ""id"": $(Esc $verses[$i].id), ""en"": $(Esc $lines[$i + 1].Trim()) }$comma")
}
$out.Add("  ]")
$out.Add("}")
$root = Split-Path -Parent (Split-Path -Parent $PSScriptRoot)
$dir = Join-Path $root "codes/backend/data/verses-en"
New-Item -ItemType Directory -Force $dir | Out-Null
$path = Join-Path $dir "$PageId.verses.en.json"
[IO.File]::WriteAllText($path, (($out -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding($false)))
"$PageId : $($verses.Count) verses written to $path"
