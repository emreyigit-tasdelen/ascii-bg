# Surum zip'i + SHA256. Kullanim: powershell -NoProfile -ExecutionPolicy Bypass -File scripts/release.ps1 [-Version 0.6]
param([string]$Version = "dev")
$ErrorActionPreference = "Stop"
Set-Location (Split-Path $PSScriptRoot -Parent)
cargo build --release
if ($LASTEXITCODE -ne 0) { throw "build basarisiz" }
$target = (cargo metadata --format-version 1 --no-deps | ConvertFrom-Json).target_directory
$exe = Join-Path $target "release/ascii-bg.exe"
if (-not (Test-Path $exe)) { throw "exe yok: $exe" }
$name = "ascii-bg-$Version-win64"
$stage = Join-Path ([IO.Path]::GetTempPath()) $name
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory $stage | Out-Null
Copy-Item $exe $stage
foreach ($f in "README.md", "LICENSE") { if (Test-Path $f) { Copy-Item $f $stage } }
New-Item -ItemType Directory dist -Force | Out-Null
$zip = "dist/$name.zip"
if (Test-Path $zip) { Remove-Item $zip }
Compress-Archive -Path "$stage/*" -DestinationPath $zip
$h = (Get-FileHash $zip -Algorithm SHA256).Hash.ToLower()
"$h  $name.zip" | Set-Content "$zip.sha256" -Encoding ascii
Write-Host "$zip`n$h"
