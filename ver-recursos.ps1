param(
  [switch]$Watch,
  [int]$IntervalSeconds = 2,
  [string]$ProcessName = 'hexforge'
)

function Get-HexforgeProcesses {
  param([string]$Name)

  $root = Get-Process -Name $Name -ErrorAction SilentlyContinue
  if (-not $root) { return @() }

  $all = Get-CimInstance Win32_Process
  $ids = [System.Collections.Generic.HashSet[int]]::new()
  foreach ($p in $root) { [void]$ids.Add([int]$p.Id) }

  $changed = $true
  while ($changed) {
    $changed = $false
    foreach ($p in $all) {
      if ($ids.Contains([int]$p.ParentProcessId) -and -not $ids.Contains([int]$p.ProcessId)) {
        [void]$ids.Add([int]$p.ProcessId)
        $changed = $true
      }
    }
  }

  foreach ($id in $ids) {
    $proc = Get-Process -Id $id -ErrorAction SilentlyContinue
    $cim = $all | Where-Object { $_.ProcessId -eq $id } | Select-Object -First 1
    if (-not $proc) { continue }
    $command = if ($cim.CommandLine) { $cim.CommandLine -replace '\s+', ' ' } else { '' }
    $kind = 'Tauri'
    if ($proc.ProcessName -eq 'msedgewebview2') {
      if ($command -match '--type=renderer') { $kind = 'WebView2 renderer' }
      elseif ($command -match '--type=gpu-process') { $kind = 'WebView2 GPU' }
      elseif ($command -match '--type=utility') { $kind = 'WebView2 utility' }
      elseif ($command -match '--type=crashpad-handler') { $kind = 'WebView2 crashpad' }
      else { $kind = 'WebView2 browser' }
    }
    [pscustomobject]@{
      PID = $proc.Id
      Proceso = $proc.ProcessName
      Tipo = $kind
      'Working set MB' = [math]::Round($proc.WorkingSet64 / 1MB, 1)
      'RAM privada MB' = [math]::Round($proc.PrivateMemorySize64 / 1MB, 1)
      'CPU (s)' = [math]::Round($proc.CPU, 1)
    }
  }
}

function Show-HexforgeResources {
  $rows = @(Get-HexforgeProcesses -Name $ProcessName)
  if ($rows.Count -eq 0) {
    Write-Host "Hexforge ($ProcessName) no está corriendo." -ForegroundColor Yellow
    Write-Host "Ábrelo con iniciar-desktop.bat." -ForegroundColor DarkGray
    return
  }

  $privateMb = ($rows | Measure-Object 'RAM privada MB' -Sum).Sum
  $wsMb = ($rows | Measure-Object 'Working set MB' -Sum).Sum
  $memory = Get-CimInstance Win32_ComputerSystem
  $totalMb = [math]::Round($memory.TotalPhysicalMemory / 1MB, 0)
  $pct = if ($totalMb -gt 0) { [math]::Round(($privateMb / $totalMb) * 100, 1) } else { 0 }

  $rows | Sort-Object 'RAM privada MB' -Descending | Format-Table -AutoSize | Out-String | Write-Host

  Write-Host ("RAM privada total: {0} MB  ({1}% de {2} MB del sistema)" -f [math]::Round($privateMb, 1), $pct, $totalMb) -ForegroundColor Green
  Write-Host ("Working set total: {0} MB  (incluye DLLs compartidas; se cuenta varias veces)" -f [math]::Round($wsMb, 1)) -ForegroundColor DarkGray
  Write-Host ("Procesos: {0}  ·  CPU acumulada: {1} s" -f $rows.Count, [math]::Round((($rows | Measure-Object 'CPU (s)' -Sum).Sum), 1)) -ForegroundColor DarkGray
  Write-Host "Nota: la RAM privada es la cifra más cercana al consumo exclusivo; el working set infla el total por las DLLs compartidas." -ForegroundColor DarkGray
}

if ($Watch) {
  while ($true) {
    Clear-Host
    Write-Host ("Hexforge · {0:HH:mm:ss}  (Ctrl+C para salir)" -f (Get-Date)) -ForegroundColor Yellow
    Write-Host ""
    Show-HexforgeResources
    Start-Sleep -Seconds ([Math]::Max(1, $IntervalSeconds))
  }
} else {
  Show-HexforgeResources
}
