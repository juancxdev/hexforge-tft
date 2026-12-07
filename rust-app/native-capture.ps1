param(
  [string]$Title = 'Hexforge',
  [string]$Out = '',
  [int]$X = -1,
  [int]$Y = -1,
  [switch]$Click,
  [switch]$RightClick,
  [switch]$DragTo,
  [switch]$Maximize,
  [switch]$PostMouse,
  [int]$ToX = -1,
  [int]$ToY = -1
)

Add-Type -AssemblyName System.Drawing
Add-Type @"
using System;
using System.Text;
using System.Runtime.InteropServices;
public class WinCap {
  [DllImport("user32.dll")] public static extern bool SetProcessDPIAware();
  [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr hWnd);
  [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr hWnd, int nCmdShow);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hWnd, out RECT r);
  [DllImport("user32.dll")] public static extern bool SetCursorPos(int x, int y);
  [DllImport("user32.dll")] public static extern void mouse_event(uint flags, uint dx, uint dy, uint data, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc cb, IntPtr l);
  [DllImport("user32.dll")] public static extern int GetWindowText(IntPtr h, StringBuilder s, int n);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr h);
  [DllImport("user32.dll")] public static extern bool BringWindowToTop(IntPtr h);
  [DllImport("user32.dll")] public static extern void keybd_event(byte vk, byte scan, uint flags, UIntPtr extra);
  [DllImport("user32.dll")] public static extern bool SwitchToThisWindow(IntPtr h, bool altTab);
  [DllImport("user32.dll")] public static extern bool PostMessage(IntPtr h, uint msg, IntPtr w, IntPtr l);
  public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
  public struct RECT { public int L, T, R, B; }
}
"@

[WinCap]::SetProcessDPIAware() | Out-Null

$script:found = [IntPtr]::Zero
$script:foundTitle = ''
[WinCap]::EnumWindows({
  param($h, $l)
  if (-not [WinCap]::IsWindowVisible($h)) { return $true }
  $sb = New-Object System.Text.StringBuilder 512
  [WinCap]::GetWindowText($h, $sb, 512) | Out-Null
  $t = $sb.ToString()
  if ($t -eq $Title) { $script:found = $h; $script:foundTitle = $t; return $false }
  return $true
}, [IntPtr]::Zero) | Out-Null

if ($script:found -eq [IntPtr]::Zero) {
  Write-Host "No encontré ventana con título exacto '$Title'." -ForegroundColor Yellow
  $titles = @()
  [WinCap]::EnumWindows({
    param($h, $l)
    if ([WinCap]::IsWindowVisible($h)) {
      $sb = New-Object System.Text.StringBuilder 512
      [WinCap]::GetWindowText($h, $sb, 512) | Out-Null
      if ($sb.ToString()) { $script:titles += $sb.ToString() }
    }
    return $true
  }, [IntPtr]::Zero) | Out-Null
  $titles | Where-Object { $_ -match 'Hexforge|hexforge' } | ForEach-Object { "  - $_" }
  exit 1
}

$rect = New-Object WinCap+RECT
# Restore/show without changing the window's own size, unless asked.
[WinCap]::ShowWindow($script:found, 9) | Out-Null
if ($Maximize) { [WinCap]::ShowWindow($script:found, 3) | Out-Null }
Start-Sleep -Milliseconds 250
# Windows' foreground lock blocks SetForegroundWindow from a background process.
# Tapping Alt briefly releases it, then we force the target window to the front.
[WinCap]::keybd_event(0x12, 0, 0, [UIntPtr]::Zero)
[WinCap]::SwitchToThisWindow($script:found, $false) | Out-Null
[WinCap]::SetForegroundWindow($script:found) | Out-Null
[WinCap]::BringWindowToTop($script:found) | Out-Null
[WinCap]::keybd_event(0x12, 0, 2, [UIntPtr]::Zero)
Start-Sleep -Milliseconds 450
[WinCap]::GetWindowRect($script:found, [ref]$rect) | Out-Null

if ($X -ge 0 -and $Y -ge 0) {
  if ($PostMouse) {
    # Deliver a synthetic mouse move straight to the window: avoids games that
    # capture or recenter the physical cursor.
    $lp = [IntPtr](($Y -shl 16) -bor ($X -band 0xFFFF))
    [WinCap]::PostMessage($script:found, 0x0200, [IntPtr]::Zero, $lp) | Out-Null
    Start-Sleep -Milliseconds 320
  } else {
    # Nudge first: SetCursorPos to the same coordinates produces no WM_MOUSEMOVE.
    [WinCap]::SetCursorPos($rect.L + $X + 4, $rect.T + $Y + 4) | Out-Null
    Start-Sleep -Milliseconds 70
    [WinCap]::SetCursorPos($rect.L + $X, $rect.T + $Y) | Out-Null
    Start-Sleep -Milliseconds 280
  }
}

if ($Click) {
  [WinCap]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 90
  [WinCap]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 400
}
if ($RightClick) {
  [WinCap]::mouse_event(0x0008, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 90
  [WinCap]::mouse_event(0x0010, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 400
}
if ($DragTo -and $ToX -ge 0 -and $ToY -ge 0) {
  [WinCap]::mouse_event(0x0002, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 150
  $steps = 12
  for ($i = 1; $i -le $steps; $i++) {
    $mx = [int]($rect.L + $X + ($ToX - $X) * $i / $steps)
    $my = [int]($rect.T + $Y + ($ToY - $Y) * $i / $steps)
    [WinCap]::SetCursorPos($mx, $my) | Out-Null
    Start-Sleep -Milliseconds 25
  }
  Start-Sleep -Milliseconds 120
  [WinCap]::mouse_event(0x0004, 0, 0, 0, [UIntPtr]::Zero)
  Start-Sleep -Milliseconds 400
}

if (-not $Out) {
  $safe = ($Title -replace '[^A-Za-z0-9]+', '-').Trim('-')
  $Out = Join-Path $env:TEMP ("hexforge-capture-" + $safe + ".png")
}

$width = $rect.R - $rect.L
$height = $rect.B - $rect.T
if ($width -le 0 -or $height -le 0) { Write-Host "Rectángulo inválido." -ForegroundColor Red; exit 1 }

$bmp = New-Object System.Drawing.Bitmap $width, $height
$gfx = [System.Drawing.Graphics]::FromImage($bmp)
$gfx.CopyFromScreen($rect.L, $rect.T, 0, 0, (New-Object System.Drawing.Size $width, $height))
$bmp.Save($Out, [System.Drawing.Imaging.ImageFormat]::Png)
$gfx.Dispose()
$bmp.Dispose()

"ventana: $($script:foundTitle)"
"rect: $($rect.L),$($rect.T) $($width)x$($height)"
"captura: $Out"
