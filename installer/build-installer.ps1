# Build Sourcetify v0.2.0 frontend + Tauri release binary + standalone Windows installer into dist\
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

    $uiDir = Join-Path $repoRoot 'ui'
    if (-not (Test-Path $uiDir)) {
        throw "Missing frontend directory at '$uiDir'."
    }

    Write-Host '==> Building React + Tailwind v4 frontend (ui/)...' -ForegroundColor Cyan
    Push-Location $uiDir
    try {
        if (-not (Test-Path (Join-Path $uiDir 'node_modules'))) {
            Write-Host '    node_modules missing; running npm.cmd ci...' -ForegroundColor DarkCyan
            npm.cmd ci
            if ($LASTEXITCODE -ne 0) {
                throw "npm.cmd ci failed with exit code $LASTEXITCODE"
            }
        }
        npm.cmd run build
        if ($LASTEXITCODE -ne 0) {
            throw "npm.cmd run build failed with exit code $LASTEXITCODE"
        }
    }
    finally {
        Pop-Location
    }

    Write-Host '==> Building sourcetify-app (Tauri v2 release)...' -ForegroundColor Cyan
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
