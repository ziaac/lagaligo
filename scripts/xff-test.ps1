# Forged-header test of the feedback rate limit on a deployed site: 7 invalid requests (body "{}", nothing is stored), each with
# another forged first X-Forwarded-For entry and another forged x-client-addr. When the forged values are ignored, all 7 share the
# key of the real address and the budget of 5 per hour is reached (429). Usage: powershell -File scripts/xff-test.ps1 [base]
param([string]$Base = "https://lagaligo.zia.ac")
$ErrorActionPreference = "Stop"
$body = Join-Path $env:TEMP "lagaligo-empty.json"
$answer = Join-Path $env:TEMP "lagaligo-answer.txt"
[IO.File]::WriteAllText($body, "{}")
Write-Output ("start {0:HH:mm:ss} UTC" -f (Get-Date).ToUniversalTime())
foreach ($i in 1..7) {
    $forwarded = "198.51.100.$(20 + $i)"
    $client = "203.0.113.$(60 + $i)"
    $code = & curl.exe -s -o $answer -w "%{http_code}" -X POST -H "content-type: application/json" -H "X-Forwarded-For: $forwarded" -H "x-client-addr: $client" --data-binary "@$body" "$Base/api/feedback"
    $text = [IO.File]::ReadAllText($answer)
    Write-Output "request $i forged X-Forwarded-For $forwarded, forged x-client-addr $client -> $code $text"
}
