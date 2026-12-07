param(
  [switch]$Debug
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$crate = Join-Path $root 'rust-app\native'
$cargo = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'

$vswhere = "${env:ProgramFiles(x86)}\Microsoft Visual Studio\Installer\vswhere.exe"
$vcvars = $null
if (Test-Path $vswhere) {
  $vsPath = & $vswhere -latest -products * -requires Microsoft.VisualStudio.Component.VC.Tools.x86.x64 -property installationPath
  if ($vsPath) {
    $candidate = Join-Path $vsPath 'VC\Auxiliary\Build\vcvars64.bat'
    if (Test-Path $candidate) { $vcvars = $candidate }
  }
}

& powershell -NoProfile -ExecutionPolicy Bypass -File (Join-Path $root 'rust-app\setup-signing.ps1')

if (-not (Test-Path $cargo)) {
  Write-Host "No encontré cargo. Instala Rust con rustup y vuelve a ejecutar." -ForegroundColor Red
  Read-Host "Pulsa Enter para salir"
  exit 1
}

$signDir = Join-Path $env:LOCALAPPDATA 'HexforgeOverlay\signing'
$signTool = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\x64\\' } |
  Sort-Object FullName -Descending |
  Select-Object -First 1

$env:RUSTC_WRAPPER = Join-Path $root 'rust-app\rustc-wrapper\HexforgeRustcWrapper.exe'
$env:HEXFORGE_PFX = Join-Path $signDir 'hexforge-local.pfx'
$env:HEXFORGE_PFX_PASS = 'hexforge'
if ($signTool) { $env:HEXFORGE_SIGNTOOL = $signTool.FullName }

Write-Host ""
if ($Debug) {
  Write-Host "  Abriendo Hexforge nativo (egui, build debug)..." -ForegroundColor Yellow
} else {
  Write-Host "  Abriendo Hexforge nativo (egui, release, sin motor web)..." -ForegroundColor Yellow
}
Write-Host "  Windows Smart App Control exige firma local; el wrapper la aplica." -ForegroundColor DarkGray
Write-Host ""

$cargoArgs = if ($Debug) { 'run' } else { 'run --release' }

Push-Location $crate
try {
  if ($vcvars) {
    & cmd.exe /c "`"$vcvars`" >nul && `"$cargo`" $cargoArgs" 2>&1
  } else {
    & $cargo $cargoArgs.Split(' ')
  }
} finally {
  Pop-Location
}

if ($LASTEXITCODE -ne 0) {
  Write-Host ""
  Write-Host "La compilación terminó con error. Revisa el mensaje anterior." -ForegroundColor Red
  Read-Host "Pulsa Enter para salir"
}
