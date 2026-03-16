# Create 5 Epic (parent) issues and link existing child issues to them.
# Run from repo root after: gh auth login
# Child issues: #9 #10 #11 #12 #13 #14 #15 #16 #17

$ErrorActionPreference = "Stop"
$ParentsDir = Join-Path $PSScriptRoot "..\docs\github-issues\parents"
$RepoRoot = Join-Path $PSScriptRoot ".."

Push-Location $RepoRoot

# Ensure epic label exists
gh label create "epic" --color "5319E7" --description "Epic / ticket parent" 2>$null

function Get-IssueBodyFromMarkdown {
    param([string]$path)
    $content = Get-Content -Path $path -Raw -Encoding UTF8
    if ($content -match '(?s)^---\r?\n.*?\r?\n---\r?\n(.*)$') {
        return $matches[1].TrimEnd()
    }
    return $content
}

function Get-TitleFromMarkdown {
    param([string]$path)
    $content = Get-Content -Path $path -Raw -Encoding UTF8
    if ($content -match 'title:\s*["'']([^"'']+)["'']') {
        return $matches[1].Trim()
    }
    return $null
}

# Create parent issues and collect their numbers
$parentFiles = @(
    @{ path = "EPIC-01-mvp-discovery-matching.md"; label = "P0" },
    @{ path = "EPIC-02-experience-realtime-notifications.md"; label = "P1" },
    @{ path = "EPIC-03-moderation.md"; label = "P1" },
    @{ path = "EPIC-04-monetisation.md"; label = "P2" },
    @{ path = "EPIC-05-completude-api.md"; label = "P2" }
)

$parentNumbers = @()
foreach ($p in $parentFiles) {
    $fullPath = Join-Path $ParentsDir $p.path
    $title = Get-TitleFromMarkdown $fullPath
    $body = Get-IssueBodyFromMarkdown $fullPath
    $bodyFile = [System.IO.Path]::GetTempFileName()
    [System.IO.File]::WriteAllText($bodyFile, $body, [System.Text.Encoding]::UTF8)
    try {
        $out = gh issue create --title $title --body-file $bodyFile --label "epic" --label $p.label 2>&1 | Out-String
        if ($out -match 'github\.com/[^/]+/[^/]+/issues/(\d+)') {
            $num = [int]$matches[1]
            $parentNumbers += $num
            Write-Host "Created Epic: $title -> #$num" -ForegroundColor Green
        }
    }
    finally {
        Remove-Item -LiteralPath $bodyFile -ErrorAction SilentlyContinue
    }
}

if ($parentNumbers.Count -ne 5) {
    Write-Error "Expected 5 parent issues, got $($parentNumbers.Count)"
}

# Child -> Epic mapping: child issue # -> parent index (0-based)
$childToParent = @{
    9 = 0;  10 = 0   # Epic 1: MVP
    11 = 1; 12 = 1   # Epic 2: Experience
    13 = 2           # Epic 3: Moderation
    14 = 3; 17 = 3   # Epic 4: Monetisation
    15 = 4; 16 = 4   # Epic 5: Completude
}

foreach ($childNum in 9..17) {
    $parentIdx = $childToParent[$childNum]
    $parentNum = $parentNumbers[$parentIdx]
    $epicLine = "**Epic:** #$parentNum"
    $currentBody = gh issue view $childNum --json body -q .body 2>$null
    if (-not $currentBody) {
        Write-Warning "Could not fetch body for #$childNum"
        continue
    }
    if ($currentBody.StartsWith("**Epic:**")) {
        Write-Host "Issue #$childNum already has Epic reference, skipping" -ForegroundColor Gray
        continue
    }
    $newBody = $epicLine + "`n`n---`n`n" + $currentBody
    $bodyFile = [System.IO.Path]::GetTempFileName()
    [System.IO.File]::WriteAllText($bodyFile, $newBody, [System.Text.Encoding]::UTF8)
    try {
        gh issue edit $childNum --body-file $bodyFile
        Write-Host "Updated #$childNum with Epic #$parentNum" -ForegroundColor Cyan
    }
    finally {
        Remove-Item -LiteralPath $bodyFile -ErrorAction SilentlyContinue
    }
}

Write-Host "`nDone. Parents: #$($parentNumbers -join ', #')" -ForegroundColor Green
Pop-Location
