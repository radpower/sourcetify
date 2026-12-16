# Build Sourcetify release binary + standalone per-user Windows installer into dist\
# PowerShell 5.1 compatible.

$ErrorActionPreference = 'Stop'

$cargoBin = Join-Path $env:USERPROFILE '.cargo\bin'
if (Test-Path $cargoBin) {
    $env:PATH = "$cargoBin;$env:PATH"
}

$repoRoot = Split-Path -Parent $PSScriptRoot
Push-Location $repoRoot

try {
    $icoPath = Join-Path $repoRoot 'assets\logo\sourcetify.ico'
    if (-not (Test-Path $icoPath)) {
        throw "Missing application icon at '$icoPath'. Ensure assets/logo/sourcetify.ico exists before building."
    }

    Write-Host '==> Building sourcetify-app (release)...' -ForegroundColor Cyan
    cargo build --release -p sourcetify-app
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release -p sourcetify-app failed with exit code $LASTEXITCODE"
    }

    $appExeSrc = Join-Path $repoRoot 'target\release\sourcetify-app.exe'
    if (-not (Test-Path $appExeSrc)) {
        throw "Expected release binary not found at '$appExeSrc'"
    }

    Write-Host '==> Building Sourcetify-Setup (release, --features embed-app)...' -ForegroundColor Cyan
    cargo build --release -p sourcetify-installer --features embed-app
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build --release -p sourcetify-installer --features embed-app failed with exit code $LASTEXITCODE"
    }

    $setupExeSrc = Join-Path $repoRoot 'target\release\Sourcetify-Setup.exe'
    if (-not (Test-Path $setupExeSrc)) {
        throw "Expected installer binary not found at '$setupExeSrc'"
    }

    $distDir = Join-Path $repoRoot 'dist'
    if (-not (Test-Path $distDir)) {
        New-Item -ItemType Directory -Path $distDir | Out-Null
    }

    $appExeDst = Join-Path $distDir 'sourcetify-app.exe'
    $setupExeDst = Join-Path $distDir 'Sourcetify-Setup.exe'

    Copy-Item -Path $appExeSrc -Destination $appExeDst -Force
    Copy-Item -Path $setupExeSrc -Destination $setupExeDst -Force

    $sumsPath = Join-Path $distDir 'SHA256SUMS.txt'
    $sumLines = Get-ChildItem -Path $distDir -Filter '*.exe' | Sort-Object Name | ForEach-Object {
        $hash = (Get-FileHash -Path $_.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
        "$hash  $($_.Name)"
    }
    Set-Content -Path $sumsPath -Value $sumLines -Encoding Ascii

    Write-Host ''
    Write-Host '==> Distribution artifacts ready in dist\:' -ForegroundColor Green
    Get-ChildItem -Path $distDir | Sort-Object Name | ForEach-Object {
        $mb = [math]::Round($_.Length / 1MB, 2)
        Write-Host ("    {0,-28} {1,12:N0} bytes ({2:N2} MB)" -f $_.Name, $_.Length, $mb)
    }
    Write-Host ''
    Get-Content -Path $sumsPath | ForEach-Object { Write-Host "    $_" }
}
finally {
    Pop-Location
}
