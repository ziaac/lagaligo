# Exact-text edit helpers for agents (see rules.md: script edits use exact matching and assert that the old text exists).
# Usage: . agents/edit-helpers.ps1; Load 'path'; Swap 'old' 'new'; Save
# Line endings of a file may be mixed. Swap matches the old text with LF or CRLF, and writes the new text with the ending that the
# old text had at its first line break (LF when it had none). It stops the script on the first problem.
$ErrorActionPreference = 'Stop'
function Load([string]$f) { $script:p = (Resolve-Path $f).Path; $script:c = [IO.File]::ReadAllText($script:p) }
function Swap([string]$old, [string]$new) {
    $pattern = ([regex]::Escape(($old -replace "`r`n", "`n"))) -replace '\\n', '\r?\n'
    $found = [regex]::Matches($script:c, $pattern)
    if ($found.Count -ne 1) { throw "expected exactly one match in $($script:p), found $($found.Count): $old" }
    $crlf = $found[0].Value.Contains("`r`n")
    $text = ($new -replace "`r`n", "`n"); if ($crlf) { $text = $text -replace "`n", "`r`n" }
    $script:c = $script:c.Remove($found[0].Index, $found[0].Length).Insert($found[0].Index, $text)
}
function Save() { [IO.File]::WriteAllText($script:p, $script:c) }
