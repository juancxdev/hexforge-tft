$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$front = Join-Path $root 'rust-app\frontend'

if (Test-Path $front) {
  Remove-Item -LiteralPath $front -Recurse -Force
}
New-Item -ItemType Directory -Force -Path $front | Out-Null

Copy-Item -LiteralPath (Join-Path $root 'index.html') -Destination $front
Copy-Item -LiteralPath (Join-Path $root 'css') -Destination $front -Recurse
Copy-Item -LiteralPath (Join-Path $root 'js') -Destination $front -Recurse
Copy-Item -LiteralPath (Join-Path $root 'data') -Destination $front -Recurse
Copy-Item -LiteralPath (Join-Path $root 'assets') -Destination $front -Recurse

Write-Host "Frontend sincronizado en $front" -ForegroundColor DarkGray
