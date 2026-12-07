$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$signDir = Join-Path $env:LOCALAPPDATA 'HexforgeOverlay\signing'
New-Item -ItemType Directory -Force -Path $signDir | Out-Null
$pfx = Join-Path $signDir 'hexforge-local.pfx'
$cer = Join-Path $signDir 'hexforge-local.cer'
$password = 'hexforge'

$cert = Get-ChildItem Cert:\CurrentUser\My |
  Where-Object { $_.Subject -eq 'CN=Hexforge Local Build' -and $_.HasPrivateKey } |
  Sort-Object NotAfter -Descending |
  Select-Object -First 1

if (-not $cert) {
  Write-Host "Creando certificado local de firma..." -ForegroundColor DarkGray
  $cert = New-SelfSignedCertificate `
    -Type CodeSigningCert `
    -Subject 'CN=Hexforge Local Build' `
    -CertStoreLocation Cert:\CurrentUser\My `
    -KeyExportPolicy Exportable `
    -NotAfter (Get-Date).AddYears(5)
}

$secure = ConvertTo-SecureString -String $password -Force -AsPlainText
Export-PfxCertificate -Cert $cert -FilePath $pfx -Password $secure | Out-Null
Export-Certificate -Cert $cert -FilePath $cer | Out-Null

$trusted = Get-ChildItem Cert:\CurrentUser\TrustedPublisher |
  Where-Object { $_.Thumbprint -eq $cert.Thumbprint } |
  Select-Object -First 1
if (-not $trusted) {
  certutil -user -addstore -f TrustedPublisher $cer | Out-Null
}

$signTool = Get-ChildItem 'C:\Program Files (x86)\Windows Kits\10\bin' -Recurse -Filter signtool.exe -ErrorAction SilentlyContinue |
  Where-Object { $_.FullName -match '\\x64\\' } |
  Sort-Object FullName -Descending |
  Select-Object -First 1
if (-not $signTool) {
  throw 'No se encontró signtool.exe del Windows SDK.'
}

$wrapperSource = Join-Path $root 'rust-app\rustc-wrapper\HexforgeRustcWrapper.cs'
$wrapperExe = Join-Path $root 'rust-app\rustc-wrapper\HexforgeRustcWrapper.exe'
$csc = 'C:\Windows\Microsoft.NET\Framework64\v4.0.30319\csc.exe'
if (-not (Test-Path $csc)) { $csc = 'C:\Windows\Microsoft.NET\Framework\v4.0.30319\csc.exe' }
if (-not (Test-Path $wrapperExe) -or (Get-Item $wrapperSource).LastWriteTime -gt (Get-Item $wrapperExe).LastWriteTime) {
  & $csc /nologo /target:exe /out:$wrapperExe $wrapperSource | Out-Null
}
& $signTool.FullName sign /f $pfx /p $password /fd SHA256 $wrapperExe | Out-Null

Write-Host "Firma local preparada (certificado $($cert.Thumbprint))." -ForegroundColor DarkGray
