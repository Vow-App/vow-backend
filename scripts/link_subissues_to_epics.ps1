# Link child issues (#9-#17) to their Epic parents (#18-#22) using GitHub Sub-issues API.
# Run from repo root. Requires: gh auth login, X-GitHub-Api-Version: 2026-03-10.
# See: https://docs.github.com/en/rest/issues/sub-issues#add-sub-issue

$ErrorActionPreference = "Stop"
$Repo = "Vow-App/vow-backend"
$ApiVersion = "2026-03-10"

# Parent Epic number -> child issue numbers (sub-issues)
$parentToChildren = @{
    18 = @(9, 10)      # Epic MVP Discovery & Matching
    19 = @(11, 12)     # Epic Experience Temps reel & Notifications
    20 = @(13)         # Epic Moderation
    21 = @(14, 17)     # Epic Monetisation
    22 = @(15, 16)     # Epic Completude API
}

# Fetch all issue IDs (number -> id)
$issueIds = @{}
foreach ($num in 9..22) {
    $id = gh api "repos/$Repo/issues/$num" --jq ".id" 2>$null
    if ($id) { $issueIds[$num] = [int]$id }
}

foreach ($parentNum in $parentToChildren.Keys | Sort-Object) {
    $childNums = $parentToChildren[$parentNum]
    foreach ($childNum in $childNums) {
        $childId = $issueIds[$childNum]
        if (-not $childId) { Write-Warning "Issue #$childNum not found"; continue }
        $body = "{`"sub_issue_id`": $childId}"
        $body | gh api --method POST `
            -H "Accept: application/vnd.github+json" `
            -H "X-GitHub-Api-Version: $ApiVersion" `
            "repos/$Repo/issues/$parentNum/sub_issues" `
            --input - 2>$null
        if ($LASTEXITCODE -eq 0) {
            Write-Host "Linked #$childNum -> Epic #$parentNum" -ForegroundColor Green
        }
        else {
            Write-Host "Skip or fail #$childNum -> #$parentNum (maybe already linked)" -ForegroundColor Gray
        }
    }
}
Write-Host "Done. Check Relationships on any issue." -ForegroundColor Cyan
