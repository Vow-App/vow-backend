# Create GitHub issues from docs/github-issues/*.md
# Prerequisite: gh auth login (from vow-backend repo root)
# Usage: .\scripts\create_github_issues.ps1 [-DryRun]

param([switch]$DryRun)

$ErrorActionPreference = "Stop"
$IssuesDir = Join-Path $PSScriptRoot "..\docs\github-issues"
$RepoRoot = Join-Path $PSScriptRoot ".."

if (-not (Test-Path $IssuesDir)) {
    Write-Error "Directory not found: $IssuesDir"
}

# Ensure we're in repo root
Push-Location $RepoRoot
try {
    # Check gh is available and authenticated
    $ghStatus = gh auth status 2>&1
    if ($LASTEXITCODE -ne 0) {
        Write-Host "GitHub CLI not authenticated. Run: gh auth login" -ForegroundColor Red
        exit 1
    }

    $files = Get-ChildItem -Path $IssuesDir -Filter "*.md" | Sort-Object Name
    foreach ($f in $files) {
        $content = Get-Content -Path $f.FullName -Raw -Encoding UTF8
        if ($content -match '(?s)^---\r?\n(.*?)\r?\n---\r?\n(.*)$') {
            $front = $matches[1]
            $body = $matches[2].TrimEnd()
            $title = $null
            if ($front -match 'title:\s*["'']([^"'']+)["'']') {
                $title = $matches[1].Trim()
            }
            if (-not $title) {
                Write-Warning "Skip $($f.Name): no title in frontmatter"
                continue
            }

            # Label from filename (e.g. 01-P0 -> P0)
            $label = "backend"
            if ($f.Name -match 'P0') { $label = "P0" }
            elseif ($f.Name -match 'P1') { $label = "P1" }
            elseif ($f.Name -match 'P2') { $label = "P2" }

            Write-Host "Creating issue: $title" -ForegroundColor Cyan
            if ($DryRun) {
                Write-Host "  [DRY RUN] Would run: gh issue create --title `"$title`" --body-file <temp> --label `"$label`"" -ForegroundColor Gray
                continue
            }

            $bodyFile = [System.IO.Path]::GetTempFileName()
            try {
                [System.IO.File]::WriteAllText($bodyFile, $body, [System.Text.Encoding]::UTF8)
                gh issue create --title $title --body-file $bodyFile --label $label
                if ($LASTEXITCODE -ne 0) {
                    Write-Warning "Failed to create issue: $title"
                }
            } finally {
                Remove-Item -LiteralPath $bodyFile -ErrorAction SilentlyContinue
            }
        }
        else {
            Write-Warning "Skip $($f.Name): no frontmatter (--- ... ---)"
        }
    }
    Write-Host "Done." -ForegroundColor Green
}
finally {
    Pop-Location
}
