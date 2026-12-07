$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent (Split-Path -Parent $MyInvocation.MyCommand.Path)
$dataPath = Join-Path $root 'data\tft-set19.json'

if (-not (Test-Path $dataPath)) {
  Write-Host "No encontré $dataPath" -ForegroundColor Red
  exit 1
}

$data = Get-Content $dataPath -Raw | ConvertFrom-Json
Add-Type -AssemblyName System.Drawing

$errors = New-Object System.Collections.Generic.List[string]
$warnings = New-Object System.Collections.Generic.List[string]

function Get-Signature([string]$path) {
  $b = [System.IO.File]::ReadAllBytes($path)
  if ($b.Length -lt 12) { return 'SHORT' }
  if ($b[0] -eq 0x89 -and $b[1] -eq 0x50 -and $b[2] -eq 0x4E -and $b[3] -eq 0x47) { return 'PNG' }
  if ($b[0] -eq 0xFF -and $b[1] -eq 0xD8) { return 'JPEG' }
  if ($b[0] -eq 0x52 -and $b[1] -eq 0x49 -and $b[2] -eq 0x46 -and $b[3] -eq 0x46) { return 'RIFF/WebP' }
  if ($b[0] -eq 0x47 -and $b[1] -eq 0x49 -and $b[2] -eq 0x46) { return 'GIF' }
  $text = [System.Text.Encoding]::ASCII.GetString($b[0..([Math]::Min(400, $b.Length - 1))])
  if ($text -match '<svg') { return 'SVG' }
  return 'OTHER'
}

function Test-Raster([string]$path, [string]$label) {
  if (-not (Test-Path $path)) {
    $errors.Add("FALTA $label (archivo no existe): $path")
    return
  }
  $sig = Get-Signature $path
  if ($sig -ne 'PNG') {
    $errors.Add("$label no es PNG real ($sig): $path")
    return
  }
  try {
    $img = [System.Drawing.Image]::FromFile($path)
    if ($img.Width -lt 16 -or $img.Height -lt 16) {
      $errors.Add("$label demasiado pequeño ($($img.Width)x$($img.Height)): $path")
    }
    $img.Dispose()
  } catch {
    $errors.Add("$label no se puede decodificar: $path ($($_.Exception.Message))")
  }
}

function Test-Svg([string]$path, [string]$label) {
  if (-not (Test-Path $path)) {
    $errors.Add("FALTA $label (archivo no existe): $path")
    return
  }
  $sig = Get-Signature $path
  if ($sig -ne 'SVG') {
    $errors.Add("$label no es SVG: $path ($sig)")
  }
}

$items = @($data.items)
$champions = @($data.champions)
$traits = @($data.traits)

# 1) Every data entry has its asset and the format is correct.
foreach ($item in $items) {
  Test-Raster (Join-Path $root "assets\items\$($item.slug).png") "objeto '$($item.slug)'"
}
foreach ($champ in $champions) {
  Test-Raster (Join-Path $root "assets\champions\$($champ.slug).png") "campeón '$($champ.slug)'"
}
foreach ($trait in $traits) {
  Test-Svg (Join-Path $root "assets\traits\$($trait.slug).svg") "trait '$($trait.slug)'"
}

# 2) References used by the UI exist in the item table.
$itemSlugs = @($items | ForEach-Object { $_.slug })
foreach ($champ in $champions) {
  foreach ($slug in @($champ.recommended)) {
    if ($slug -notin $itemSlugs) {
      $errors.Add("recommended de '$($champ.slug)' apunta a un objeto inexistente: '$slug'")
    }
  }
}
foreach ($item in $items) {
  foreach ($slug in @($item.buildsFrom)) {
    if ($slug -notin $itemSlugs) {
      $errors.Add("buildsFrom de '$($item.slug)' apunta a un objeto inexistente: '$slug'")
    }
  }
}

# 3) Extra files not referenced by the data (warning only).
$itemFiles = @(Get-ChildItem (Join-Path $root 'assets\items') -Filter *.png | ForEach-Object { $_.BaseName })
$champFiles = @(Get-ChildItem (Join-Path $root 'assets\champions') -Filter *.png | ForEach-Object { $_.BaseName })
$traitFiles = @(Get-ChildItem (Join-Path $root 'assets\traits') -Filter *.svg | ForEach-Object { $_.BaseName })
foreach ($file in $itemFiles) { if ($file -notin $itemSlugs) { $warnings.Add("objeto sin datos: $file.png") } }
foreach ($file in $champFiles) { if ($file -notin @($champions | ForEach-Object { $_.slug })) { $warnings.Add("campeón sin datos: $file.png") } }
foreach ($file in $traitFiles) { if ($file -notin @($traits | ForEach-Object { $_.slug })) { $warnings.Add("trait sin datos: $file.svg") } }

Write-Host ""
Write-Host ("Datos: {0} campeones, {1} objetos, {2} traits" -f $champions.Count, $items.Count, $traits.Count)
Write-Host ("Assets: {0} campeones, {1} objetos, {2} traits" -f $champFiles.Count, $itemFiles.Count, $traitFiles.Count)
Write-Host ""

if ($warnings.Count -gt 0) {
  Write-Host "Avisos:" -ForegroundColor Yellow
  $warnings | ForEach-Object { Write-Host "  - $_" -ForegroundColor Yellow }
  Write-Host ""
}

if ($errors.Count -gt 0) {
  Write-Host "ERRORES ($($errors.Count)):" -ForegroundColor Red
  $errors | ForEach-Object { Write-Host "  - $_" -ForegroundColor Red }
  exit 1
}

Write-Host "Validación correcta: todos los assets existen y tienen el formato esperado." -ForegroundColor Green
exit 0
