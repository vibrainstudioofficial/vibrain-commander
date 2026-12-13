# Build Portable ZIP and Windows Setup Installer for Vibrain Commander
param(
    [string]$Version = "1.0.0",
    [switch]$SkipBuild
)

$ErrorActionPreference = "Stop"
$ProgressPreference = "SilentlyContinue"
$Root = Split-Path -Parent $PSScriptRoot
$DistDir = Join-Path $Root "dist"
$ExeSrc = Join-Path $Root "target\release\commander.exe"

if (-not $SkipBuild) {
    Write-Host "==> Building release executable..." -ForegroundColor Cyan
    Push-Location $Root
    cargo build --release
    if ($LASTEXITCODE -ne 0) { Pop-Location; exit $LASTEXITCODE }
    Pop-Location
}

if (-not (Test-Path $ExeSrc)) {
    throw "Release binary not found at $ExeSrc"
}

New-Item -ItemType Directory -Force $DistDir | Out-Null

# 1. Build Portable ZIP
$PortableName = "VibrainCommander-$Version-win64-portable"
$StageDir = Join-Path $DistDir $PortableName
$ZipPath = Join-Path $DistDir "$PortableName.zip"

if (Test-Path $StageDir) { Remove-Item -Recurse -Force $StageDir }
if (Test-Path $ZipPath) { Remove-Item -Force $ZipPath }
New-Item -ItemType Directory -Force $StageDir | Out-Null

Copy-Item $ExeSrc (Join-Path $StageDir "VibrainCommander.exe")
Copy-Item (Join-Path $Root "README.md") (Join-Path $StageDir "README.md")
Copy-Item (Join-Path $Root "LICENSE") (Join-Path $StageDir "LICENSE")
"Portable mode enabled: config.toml is stored in this folder instead of %APPDATA%." |
    Set-Content -Path (Join-Path $StageDir "portable.flag") -Encoding UTF8

Compress-Archive -Path "$StageDir\*" -DestinationPath $ZipPath -CompressionLevel Optimal
Remove-Item -Recurse -Force $StageDir
Write-Host "==> Created Portable ZIP: $ZipPath" -ForegroundColor Green

# 2. Build Windows Setup Installer via Inno Setup
$IsccCandidates = @(
    "C:\Program Files (x86)\Inno Setup 6\ISCC.exe",
    "C:\Program Files\Inno Setup 6\ISCC.exe",
    "$env:LOCALAPPDATA\Programs\Inno Setup 6\ISCC.exe"
)
$Iscc = $IsccCandidates | Where-Object { Test-Path $_ } | Select-Object -First 1
if (-not $Iscc) {
    $cmd = Get-Command iscc -ErrorAction SilentlyContinue
    if ($cmd) { $Iscc = $cmd.Source }
}

if ($Iscc) {
    Write-Host "==> Building Windows Setup via Inno Setup ($Iscc)..." -ForegroundColor Cyan
    & $Iscc (Join-Path $Root "installer\vibrain-commander.iss")
    if ($LASTEXITCODE -ne 0) { exit $LASTEXITCODE }
    Write-Host "==> Created Setup Installer in $DistDir" -ForegroundColor Green
} else {
    Write-Warning "Inno Setup (ISCC.exe) not found. Skipping Setup.exe build."
}

# 3. Generate SHA256 Checksums
$ChecksumsPath = Join-Path $DistDir "SHA256SUMS.txt"
$Artifacts = Get-ChildItem -Path $DistDir -File | Where-Object { $_.Extension -in ".zip", ".exe" }
$Lines = foreach ($f in $Artifacts) {
    $hash = (Get-FileHash -Path $f.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
    "$hash  $($f.Name)"
}
$Lines | Set-Content -Path $ChecksumsPath -Encoding UTF8
Write-Host "==> Wrote checksums to $ChecksumsPath" -ForegroundColor Green
Get-ChildItem $DistDir | Select-Object Name, @{Name='SizeMB';Expression={[math]::Round($_.Length / 1MB, 2)}} | Format-Table -AutoSize
