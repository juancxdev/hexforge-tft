param(
  [int]$Port = 5519,
  [switch]$NoOpen
)

$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $MyInvocation.MyCommand.Path
$prefix = "http://localhost:$Port/"
$mime = @{
  '.html' = 'text/html; charset=utf-8'
  '.css'  = 'text/css; charset=utf-8'
  '.js'   = 'text/javascript; charset=utf-8'
  '.json' = 'application/json; charset=utf-8'
  '.svg'  = 'image/svg+xml'
  '.png'  = 'image/png'
  '.jpg'  = 'image/jpeg'
  '.jpeg' = 'image/jpeg'
  '.webp' = 'image/webp'
  '.ico'  = 'image/x-icon'
  '.woff' = 'font/woff'
  '.woff2'= 'font/woff2'
}

$listener = [System.Net.Sockets.TcpListener]::new([System.Net.IPAddress]::Loopback, $Port)
try {
  $listener.Start()
} catch {
  Write-Host ""
  Write-Host "  No pude abrir el puerto $Port." -ForegroundColor Red
  Write-Host "  Puede que Hexforge ya esté abierto en otra ventana." -ForegroundColor Yellow
  Write-Host "  Cierra esa ventana o abre http://localhost:$Port/" -ForegroundColor DarkGray
  Write-Host ""
  Read-Host "Pulsa Enter para salir"
  exit 1
}
Write-Host ""
Write-Host "  HEXFORGE local server" -ForegroundColor Yellow
Write-Host "  $prefix" -ForegroundColor Cyan
Write-Host "  Ctrl+C para detener." -ForegroundColor DarkGray
Write-Host ""

if (-not $NoOpen) {
  Start-Process $prefix
}

try {
  while ($true) {
    $client = $listener.AcceptTcpClient()
    try {
      $client.ReceiveTimeout = 5000
      $stream = $client.GetStream()
      $reader = [System.IO.StreamReader]::new($stream, [System.Text.Encoding]::ASCII, $false, 1024, $true)

      $requestLine = $reader.ReadLine()
      if ([string]::IsNullOrWhiteSpace($requestLine)) { continue }

      $parts = $requestLine.Split(' ')
      $method = $parts[0]
      $rawTarget = $parts[1]

      while ($true) {
        $line = $reader.ReadLine()
        if ([string]::IsNullOrEmpty($line)) { break }
      }

      $target = $rawTarget.Split('?')[0]
      $target = [System.Uri]::UnescapeDataString($target)

      if ($target -eq '/' -or $target -eq '') {
        $relative = 'index.html'
      } else {
        $relative = $target.TrimStart('/')
      }

      $fullPath = [System.IO.Path]::GetFullPath((Join-Path $root $relative))
      $rootFull = [System.IO.Path]::GetFullPath($root)
      if (-not $fullPath.StartsWith($rootFull, [System.StringComparison]::OrdinalIgnoreCase)) {
        $status = '403 Forbidden'
        $bytes = [System.Text.Encoding]::UTF8.GetBytes('403 Forbidden')
        $contentType = 'text/plain; charset=utf-8'
      } elseif (-not (Test-Path -LiteralPath $fullPath -PathType Leaf)) {
        $status = '404 Not Found'
        $bytes = [System.Text.Encoding]::UTF8.GetBytes('404 Not Found')
        $contentType = 'text/plain; charset=utf-8'
      } else {
        $status = '200 OK'
        $bytes = [System.IO.File]::ReadAllBytes($fullPath)
        $ext = [System.IO.Path]::GetExtension($fullPath).ToLowerInvariant()
        $contentType = if ($mime.ContainsKey($ext)) { $mime[$ext] } else { 'application/octet-stream' }
      }

      $bodyAllowed = ($method -ne 'HEAD')
      $header = "HTTP/1.1 $status`r`nContent-Type: $contentType`r`nContent-Length: $($bytes.Length)`r`nCache-Control: no-store`r`nConnection: close`r`n`r`n"
      $headerBytes = [System.Text.Encoding]::ASCII.GetBytes($header)
      $stream.Write($headerBytes, 0, $headerBytes.Length)
      if ($bodyAllowed) { $stream.Write($bytes, 0, $bytes.Length) }
      $stream.Flush()
      $reader.Dispose()
      $stream.Dispose()
    } catch {
      Write-Host "Request error: $($_.Exception.Message)" -ForegroundColor DarkRed
    } finally {
      $client.Close()
    }
  }
} finally {
  $listener.Stop()
}
