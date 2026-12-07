$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$cache = Join-Path $env:LOCALAPPDATA 'HexforgeOverlay'
$electronDir = Join-Path $cache 'electron'
$electronExe = Join-Path $electronDir 'electron.exe'
$version = 'v45.6.1'
$zip = Join-Path $cache 'electron-win32-x64.zip'

if (-not (Test-Path $electronExe)) {
  New-Item -ItemType Directory -Force -Path $cache | Out-Null
  if (-not (Test-Path $zip) -or (Get-Item $zip).Length -lt 100MB) {
    Write-Host ""
    Write-Host "  Descargando el runtime de escritorio (solo la primera vez, ~151 MB)..." -ForegroundColor Yellow
    $ProgressPreference = 'SilentlyContinue'
    Invoke-WebRequest -Uri "https://github.com/electron/electron/releases/download/$version/electron-$version-win32-x64.zip" -OutFile $zip -UseBasicParsing -TimeoutSec 900
  }
  Write-Host "  Extrayendo..." -ForegroundColor Yellow
  Expand-Archive -LiteralPath $zip -DestinationPath $electronDir -Force
}

if (-not (Test-Path $electronExe)) {
  Write-Host "No se pudo preparar Electron." -ForegroundColor Red
  Read-Host "Pulsa Enter para salir"
  exit 1
}

$appDir = Join-Path $root 'desktop'
Write-Host ""
Write-Host "  Abriendo Hexforge Desktop..." -ForegroundColor Green
Write-Host "  Overlay sin marco: Ctrl+Shift+O" -ForegroundColor DarkGray
Write-Host "  Mostrar/ocultar: Ctrl+Shift+H" -ForegroundColor DarkGray
Write-Host ""

Start-Process -FilePath $electronExe -ArgumentList @("`"$appDir`"") -WorkingDirectory $appDir
