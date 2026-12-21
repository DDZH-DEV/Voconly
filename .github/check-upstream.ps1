# Check how far official xinkyle/Voconly main is ahead of this fork.
# Usage: powershell -NoProfile -File .github/check-upstream.ps1

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
Set-Location $repoRoot

$tracked = (Get-Content -Raw .upstream-revision).Trim()
Write-Host "Tracked upstream revision: $tracked"

try {
  $tip = Invoke-RestMethod -Uri 'https://api.github.com/repos/xinkyle/Voconly/commits/main' -Headers @{
    Accept = 'application/vnd.github+json'
    'User-Agent' = 'Voconly-upstream-check'
  }
} catch {
  Write-Error "Failed to query GitHub API: $_"
  exit 1
}

$tipSha = $tip.sha
Write-Host "Official main tip:        $tipSha"
Write-Host "Message: $($tip.commit.message.Split("`n")[0])"
Write-Host "Date:    $($tip.commit.author.date)"

if ($tipSha -eq $tracked) {
  Write-Host ''
  Write-Host 'OK: already synced with official main (.upstream-revision matches tip).'
  exit 0
}

Write-Host ''
Write-Host 'Official main has moved. Compare:'
Write-Host "  https://github.com/xinkyle/Voconly/compare/${tracked}...xinkyle:main"
Write-Host "  https://github.com/xinkyle/Voconly/compare/DDZH-DEV:main...xinkyle:main"
Write-Host ''
Write-Host 'Merge steps: see UPSTREAM.md'
exit 2
