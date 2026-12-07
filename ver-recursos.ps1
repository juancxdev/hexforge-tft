param(
  [switch]$Watch,
  [int]$IntervalSeconds = 2,
  [string]$ProcessName = ''
)

if (-not $ProcessName) {
  if (Get-Process -Name 'hexforge-native' -ErrorAction SilentlyContinue) {
    $ProcessName = 'hexforge-native'
  } elseif (Get-Process -Name 'hexforge' -ErrorAction SilentlyContinue) {
    $ProcessName = 'hexforge'
  } else {
    $ProcessName = 'hexforge-native'
  }
}

function Get-HexforgeProcesses {
  param([string]$Name)

  $root = Get-Process -Name $Name -ErrorAction SilentlyContinue
  if (-not $root) { return @() }

  $all = Get-CimInstance Win32_Process
  $perf = Get-CimInstance Win32_PerfFormattedData_PerfProc_Process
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
    $counter = $perf | Where-Object { $_.IDProcess -eq $id } | Select-Object -First 1
    if (-not $proc) { continue }

    $command = if ($cim.CommandLine) { $cim.CommandLine -replace '\s+', ' ' } else { '' }
    $kind = 'App nativa'
    if ($proc.ProcessName -eq 'msedgewebview2') {
      if ($command -match '--type=renderer') { $kind = 'WebView2 renderer' }
      elseif ($command -match '--type=gpu-process') { $kind = 'WebView2 GPU' }
      elseif ($command -match '--type=utility') { $kind = 'WebView2 utility' }
      elseif ($command -match '--type=crashpad-handler') { $kind = 'WebView2 crashpad' }
      else { $kind = 'WebView2 browser' }
    }

    $residentPrivate = if ($counter) { $counter.WorkingSetPrivate } else { 0 }
    $privateCommit = if ($counter) { $counter.PrivateBytes } else { $proc.PrivateMemorySize64 }
    $workingSet = if ($counter) { $counter.WorkingSet } else { $proc.WorkingSet64 }
    $cpu = if ($counter) { $counter.PercentProcessorTime } else { 0 }

    [pscustomobject]@{
      PID = $proc.Id
      Proceso = $proc.ProcessName
      Tipo = $kind
      'RAM residente privada MB' = [math]::Round($residentPrivate / 1MB, 1)
      'Commit privado MB' = [math]::Round($privateCommit / 1MB, 1)
      'Working set MB' = [math]::Round($workingSet / 1MB, 1)
      'CPU %' = $cpu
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

  $residentMb = ($rows | Measure-Object 'RAM residente privada MB' -Sum).Sum
  $commitMb = ($rows | Measure-Object 'Commit privado MB' -Sum).Sum
  $wsMb = ($rows | Measure-Object 'Working set MB' -Sum).Sum
  $cpu = ($rows | Measure-Object 'CPU %' -Sum).Sum
  $memory = Get-CimInstance Win32_ComputerSystem
  $totalMb = [math]::Round($memory.TotalPhysicalMemory / 1MB, 0)
  $pct = if ($totalMb -gt 0) { [math]::Round(($residentMb / $totalMb) * 100, 2) } else { 0 }

  $rows | Sort-Object 'RAM residente privada MB' -Descending | Format-Table -AutoSize | Out-String | Write-Host

  Write-Host ("RAM privada residente: {0} MB  ({1}% de {2} MB del sistema)" -f [math]::Round($residentMb, 1), $pct, $totalMb) -ForegroundColor Green
  Write-Host ("Commit privado: {0} MB  (memoria reservada; puede no estar toda en RAM)" -f [math]::Round($commitMb, 1)) -ForegroundColor DarkGray
  Write-Host ("Suma de working sets: {0} MB  (no es RAM única; incluye DLLs compartidas repetidas)" -f [math]::Round($wsMb, 1)) -ForegroundColor DarkGray
  Write-Host ("Procesos: {0}  ·  CPU instantánea: {1}%" -f $rows.Count, [math]::Round($cpu, 1)) -ForegroundColor DarkGray
  Write-Host "" 
  Write-Host "Para el consumo real, usa «RAM privada residente»: excluye DLLs compartidas y páginas no residentes." -ForegroundColor DarkGray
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
