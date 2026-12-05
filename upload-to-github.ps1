param(
    [string]$RepoUrl = "",
    [string]$Branch = "main",
    [string]$Message = "",
    [switch]$CreateTag
)

$ErrorActionPreference = "Stop"
Set-Location $PSScriptRoot

if (-not (Get-Command git -ErrorAction SilentlyContinue)) {
    Write-Host "[ERROR] Git is not installed or not in PATH." -ForegroundColor Red
    Write-Host "Please install Git for Windows first: https://git-scm.com/download/win"
    exit 1
}

# Read workspace version from Cargo.toml and form the G-<semver> display tag.
$cargoToml = Get-Content -Raw -Encoding UTF8 (Join-Path $PSScriptRoot "Cargo.toml")
$semver = "1.0.0"
if ($cargoToml -match '(?ms)\[workspace\.package\][^\[]*?version\s*=\s*"([^"]+)"') {
    $semver = $Matches[1]
}
$displayVersion = "G-$semver"

Write-Host "==================================================" -ForegroundColor Cyan
Write-Host " OxideTerm GitHub Upload & Portable Build Trigger" -ForegroundColor Cyan
Write-Host " Version: $displayVersion (Cargo: $semver)" -ForegroundColor Cyan
Write-Host "==================================================" -ForegroundColor Cyan

# Initialize git repository if needed.
if (-not (Test-Path (Join-Path $PSScriptRoot ".git"))) {
    Write-Host "Initializing new Git repository on branch '$Branch'..." -ForegroundColor Yellow
    git init -b $Branch
    if ($LASTEXITCODE -ne 0) {
        git init
        git checkout -b $Branch
    }
}

# Configure origin remote.
$existingOrigin = ""
try {
    $existingOrigin = (git remote get-url origin 2>$null | Out-String).Trim()
} catch {
    $existingOrigin = ""
}

if ([string]::IsNullOrWhiteSpace($RepoUrl)) {
    if (-not [string]::IsNullOrWhiteSpace($existingOrigin)) {
        Write-Host "Current GitHub remote (origin): $existingOrigin" -ForegroundColor Green
        $RepoUrl = $existingOrigin
    } else {
        $RepoUrl = (Read-Host "Enter your GitHub repository URL (e.g. https://github.com/user/oxideterm.git)").Trim()
        if ([string]::IsNullOrWhiteSpace($RepoUrl)) {
            Write-Host "[ERROR] Repository URL cannot be empty." -ForegroundColor Red
            exit 1
        }
    }
}

if ([string]::IsNullOrWhiteSpace($existingOrigin)) {
    git remote add origin $RepoUrl
} elseif ($existingOrigin -ne $RepoUrl) {
    git remote set-url origin $RepoUrl
}

# Ensure user.name and user.email exist locally before committing.
$gitName = (git config user.name 2>$null | Out-String).Trim()
$gitEmail = (git config user.email 2>$null | Out-String).Trim()
if ([string]::IsNullOrWhiteSpace($gitName)) {
    $inputName = (Read-Host "Git user.name is not set. Enter your name").Trim()
    if (-not [string]::IsNullOrWhiteSpace($inputName)) {
        git config user.name $inputName
    }
}
if ([string]::IsNullOrWhiteSpace($gitEmail)) {
    $inputEmail = (Read-Host "Git user.email is not set. Enter your email").Trim()
    if (-not [string]::IsNullOrWhiteSpace($inputEmail)) {
        git config user.email $inputEmail
    }
}

# Stage and commit all changes.
Write-Host "Staging files..." -ForegroundColor Yellow
git add -A

$pendingStatus = (git status --porcelain | Out-String).Trim()
if (-not [string]::IsNullOrWhiteSpace($pendingStatus)) {
    if ([string]::IsNullOrWhiteSpace($Message)) {
        $Message = "Release $displayVersion"
    }
    Write-Host "Committing changes: $Message" -ForegroundColor Yellow
    git commit -m $Message
    if ($LASTEXITCODE -ne 0) {
        Write-Host "[ERROR] git commit failed." -ForegroundColor Red
        exit $LASTEXITCODE
    }
} else {
    Write-Host "Working tree clean; pushing existing commits." -ForegroundColor Green
}

# Push main branch (automatically triggers build-portable.yml and publishes Release G-<version>).
Write-Host "Pushing branch '$Branch' to origin..." -ForegroundColor Yellow
git push -u origin $Branch
if ($LASTEXITCODE -ne 0) {
    Write-Host "[ERROR] git push failed. Check your GitHub credentials/token and repository permissions." -ForegroundColor Red
    exit $LASTEXITCODE
}

if ($CreateTag.IsPresent) {
    Write-Host "Creating and pushing tag '$displayVersion'..." -ForegroundColor Yellow
    git tag -f $displayVersion
    git push -f origin "refs/tags/$displayVersion"
}

# Print helpful GitHub Actions & Releases links.
$webUrl = $RepoUrl -replace '\.git$', ''
if ($webUrl -match '^git@github\.com:(.+)$') {
    $webUrl = "https://github.com/$($Matches[1])"
}
Write-Host ""
Write-Host "Upload complete! GitHub Actions is now building macOS (arm64/x64) & Windows (x64) portable packages." -ForegroundColor Green
Write-Host "Actions  : $webUrl/actions" -ForegroundColor Cyan
Write-Host "Releases : $webUrl/releases" -ForegroundColor Cyan
