# Measures the manuscript page against the real lexicon in the LOCAL database and writes docs/viewer-measurements.md.
# Starts the local stack (docker compose), reads GET /api/manuscript/pages/<id> through the frontend proxy, then stops the stack.
# Usage: powershell -File scripts/measure-viewer.ps1
# docker compose writes progress to stderr, which Windows PowerShell 5.1 treats as an error under "Stop".
# Failures are checked with $LASTEXITCODE and with explicit throws instead.
$ErrorActionPreference = "Continue"
Set-Location (Split-Path -Parent $PSScriptRoot)
if (-not (Test-Path .env)) { throw ".env is missing. Copy .env.example to .env first." }
$port = 3000
$envLines = Get-Content .env | Where-Object { $_ -match '^FRONTEND_PORT=' }
if ($envLines) { $port = [int](($envLines | Select-Object -First 1) -replace '^FRONTEND_PORT=', '') }
$base = "http://localhost:$port"

docker compose down 2>&1 | Out-Null
docker compose up -d --build 2>&1 | Out-Null
if ($LASTEXITCODE -ne 0) { throw "docker compose up failed" }

try {
    $health = $null
    for ($i = 0; $i -lt 60; $i++) {
        try {
            $health = (Invoke-WebRequest -UseBasicParsing "$base/api/health" -TimeoutSec 5).Content | ConvertFrom-Json
            if ($health.status -eq "ok" -and $health.manuscript.status -ne $null) { break }
        } catch { Start-Sleep -Seconds 3 }
    }
    if (-not $health -or $health.status -ne "ok") { throw "the stack did not become healthy" }
    if ($health.manuscript.status -ne "ok") { throw "manuscript status is $($health.manuscript.status)" }
    $pageId = $health.manuscript.page_id
    $entries = $health.lexicon.entries
    $readings = $health.lexicon.readings

    $times = @()
    $content = $null
    for ($run = 1; $run -le 5; $run++) {
        $watch = [System.Diagnostics.Stopwatch]::StartNew()
        $content = (Invoke-WebRequest -UseBasicParsing "$base/api/manuscript/pages/$pageId" -TimeoutSec 120).Content
        $watch.Stop()
        $times += [int]$watch.ElapsedMilliseconds
    }
    $body = $content | ConvertFrom-Json
    $words = @($body.page.lines | ForEach-Object { $_.words } | Where-Object { $_.kind -ne "mark" })
    $readingsOf = @($words | ForEach-Object { $_.reading })

    function Count($items, $property) {
        $items | Group-Object $property | Sort-Object Name | ForEach-Object { "| ``$($_.Name)`` | $($_.Count) |" }
    }
    $withText = @($readingsOf | Where-Object { $_.decoded_text })
    $counts = @($withText | ForEach-Object { [int]$_.candidate_count } | Sort-Object)
    $median = $counts[[int](($counts.Count - 1) / 2)]
    $maximum = ($counts | Measure-Object -Maximum).Maximum
    $truncated = @($withText | Where-Object { $_.truncated }).Count
    $split = @($words | Where-Object { $_.split })
    $oos = @($withText | Where-Object { $_.out_of_scope_reason } | ForEach-Object { $_.out_of_scope_reason.code })
    $sorted = $times | Sort-Object
    $date = Get-Date -Format "yyyy-MM-dd"

    $out = New-Object System.Collections.Generic.List[string]
    $out.Add("# Manuscript viewer measurements")
    $out.Add("")
    $out.Add("Written by ``scripts/measure-viewer.ps1`` on $date. Page ``$pageId`` against the local lexicon ($entries entries, $readings readings), read through the frontend proxy. Nothing here is accuracy. The counts say how the code classified the words of this page.")
    $out.Add("")
    $out.Add("## Words by marker tier")
    $out.Add("")
    $out.Add("The marker tier is the lowest of the Engine tier, the cap of the status (``edition_aligned``: at most flagged), and the cap of the legibility.")
    $out.Add("")
    $out.Add("| Tier | Words |")
    $out.Add("|---|---|")
    Count $readingsOf "marker_tier" | ForEach-Object { $out.Add($_) }
    $out.Add("")
    $out.Add("Total words with a marker: $($words.Count). Marks: $($body.marker_counts.marks). Counts from the API: proven $($body.marker_counts.proven), flagged $($body.marker_counts.flagged), out of scope $($body.marker_counts.out_of_scope).")
    $out.Add("")
    $out.Add("## Words by marker reason")
    $out.Add("")
    $out.Add("| Reason | Words |")
    $out.Add("|---|---|")
    Count $readingsOf "marker_reason" | ForEach-Object { $out.Add($_) }
    $out.Add("")
    $out.Add("## Words by Engine tier (before the caps)")
    $out.Add("")
    $out.Add("| Engine tier | Words |")
    $out.Add("|---|---|")
    Count $withText "engine_tier" | ForEach-Object { $out.Add($_) }
    $out.Add("")
    $out.Add("## Candidates and evidence")
    $out.Add("")
    $out.Add("| Item | Value |")
    $out.Add("|---|---|")
    $out.Add("| Words decoded | $($withText.Count) |")
    $out.Add("| Candidates per word, median | $median |")
    $out.Add("| Candidates per word, maximum | $maximum |")
    $out.Add("| Words whose list was cut by the cap of 50 | $truncated |")
    $out.Add("| Words with lexicon evidence for the first order | $(@($withText | Where-Object { $_.order_basis -eq 'evidence' }).Count) |")
    $out.Add("| Words ordered by the fixed rule only | $(@($withText | Where-Object { $_.order_basis -eq 'fixed_rule' }).Count) |")
    $out.Add("| Words without any candidate | $(@($withText | Where-Object { $_.order_basis -eq 'none' }).Count) |")
    $out.Add("| Words where the evidence lookup failed | $($body.evidence_unavailable_words) |")
    $out.Add("")
    if ($oos.Count -gt 0) {
        $out.Add("Out of scope by the Engine, by reason:")
        $out.Add("")
        $out.Add("| Reason | Words |")
        $out.Add("|---|---|")
        $oos | Group-Object | Sort-Object Name | ForEach-Object { $out.Add("| ``$($_.Name)`` | $($_.Count) |") }
        $out.Add("")
    }
    $out.Add("## Split words")
    $out.Add("")
    $partnered = @($split | Where-Object { $_.reading.joined_with }).Count
    $out.Add("$($split.Count) fragments. $partnered have a partner and are decoded as the joined word. Marker tiers of the fragments: " + (($split | Group-Object { $_.reading.marker_tier } | ForEach-Object { "$($_.Name) $($_.Count)" }) -join ", ") + ".")
    $out.Add("")
    $out.Add("## Time to build the page")
    $out.Add("")
    $out.Add("Five requests in a row, in milliseconds: $($times -join ', '). Median $($sorted[2]). Nothing is cached, so every request decodes every word with one lexicon query per distinct text.")
    $out.Add("")
    $out.Add("## What this does not show")
    $out.Add("")
    $out.Add("- It does not say that a Lontara word is a correct reading of the manuscript. The text is derived from an edition by rule and has not been checked by a reader of Lontara.")
    $out.Add("- It does not say that a word box sits on the right word. The boxes are shares of the line.")
    $out.Add("- A candidate count is the number of readings that pass the forward check, not a likelihood.")
    [System.IO.File]::WriteAllText((Join-Path (Get-Location) "docs/viewer-measurements.md"), (($out -join "`n") + "`n"), (New-Object System.Text.UTF8Encoding $false))
    Write-Host "Wrote docs/viewer-measurements.md"
} finally {
    docker compose down 2>&1 | Out-Null
}
