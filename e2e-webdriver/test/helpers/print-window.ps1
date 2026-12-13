param([Parameter(Mandatory=$true)][string]$OutPath)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @"
using System;
using System.Runtime.InteropServices;
using System.Text;
public class WinCap {
  [StructLayout(LayoutKind.Sequential)]
  public struct RECT { public int Left; public int Top; public int Right; public int Bottom; }
  public delegate bool EnumWindowsProc(IntPtr hWnd, IntPtr lParam);
  [DllImport("user32.dll")] public static extern bool PrintWindow(IntPtr hwnd, IntPtr hdc, uint flags);
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr hwnd, out RECT rect);
  [DllImport("user32.dll")] public static extern bool EnumWindows(EnumWindowsProc lpEnumFunc, IntPtr lParam);
  [DllImport("user32.dll")] public static extern uint GetWindowThreadProcessId(IntPtr hWnd, out uint lpdwProcessId);
  [DllImport("user32.dll")] public static extern bool IsWindowVisible(IntPtr hWnd);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern int GetClassName(IntPtr hWnd, StringBuilder lpClassName, int nMaxCount);
  [DllImport("user32.dll")] public static extern IntPtr GetThreadDesktop(uint tid);
  [DllImport("user32.dll", CharSet=CharSet.Unicode)] public static extern bool GetUserObjectInformationW(IntPtr hObj, int index, StringBuilder info, uint len, out uint needed);
  [DllImport("kernel32.dll")] public static extern uint GetCurrentThreadId();
}
"@
Add-Type -AssemblyName System.Drawing

# The capture must run on the interactive desktop. A virtual desktop (for
# example the one an RPA tool opens) renders a different frame, so the probe
# would capture the wrong picture.
$desk = [WinCap]::GetThreadDesktop([WinCap]::GetCurrentThreadId())
$sb = New-Object System.Text.StringBuilder 256
$need = 0
[void][WinCap]::GetUserObjectInformationW($desk, 2, $sb, 256, [ref]$need)
$deskName = $sb.ToString()
if ($deskName -notmatch 'Default') { throw "NOT_DEFAULT_DESKTOP: $deskName" }

# FORK-MODIFICATION 2026-12-11: the process is called "fluxfile" since the
# rename (the old name made this helper fail with NO_MAIN_WINDOW every time).
$processIds = @()
foreach ($name in @('fluxfile', 'FluxFile')) {
  $processIds += @(Get-Process -Name $name -ErrorAction SilentlyContinue | ForEach-Object { $_.Id })
}
if ($processIds.Count -eq 0) { throw 'NO_MAIN_WINDOW' }

# Process.MainWindowHandle is unreliable for this app: it lands on the 15x15
# tray window. Enumerate the top level windows instead and take the visible
# "Tauri Window" with the largest area (the main window), which is the frame
# the visual baseline compares.
$script:bestHwnd = [IntPtr]::Zero
$script:bestArea = 0
$callback = [WinCap+EnumWindowsProc]{
  param([IntPtr]$hWnd, [IntPtr]$lParam)
  $pidValue = 0
  [void][WinCap]::GetWindowThreadProcessId($hWnd, [ref]$pidValue)
  if ($processIds -notcontains [int]$pidValue) { return $true }
  if (-not [WinCap]::IsWindowVisible($hWnd)) { return $true }
  $className = New-Object System.Text.StringBuilder 256
  [void][WinCap]::GetClassName($hWnd, $className, 256)
  if ($className.ToString() -ne 'Tauri Window') { return $true }
  $candidateRect = New-Object WinCap+RECT
  [void][WinCap]::GetWindowRect($hWnd, [ref]$candidateRect)
  $candidateWidth = $candidateRect.Right - $candidateRect.Left
  $candidateHeight = $candidateRect.Bottom - $candidateRect.Top
  if ($candidateWidth -le 0 -or $candidateHeight -le 0) { return $true }
  $candidateArea = $candidateWidth * $candidateHeight
  if ($candidateArea -gt $script:bestArea) {
    $script:bestArea = $candidateArea
    $script:bestHwnd = $hWnd
  }
  return $true
}
[void][WinCap]::EnumWindows($callback, [IntPtr]::Zero)

if ($script:bestHwnd -eq [IntPtr]::Zero) { throw 'NO_MAIN_WINDOW' }
$hwnd = $script:bestHwnd
$rect = New-Object WinCap+RECT
[void][WinCap]::GetWindowRect($hwnd, [ref]$rect)
$w = $rect.Right - $rect.Left
$h = $rect.Bottom - $rect.Top
if ($w -le 0 -or $h -le 0) { throw "BAD_RECT: ${w}x${h}" }
$bmp = New-Object System.Drawing.Bitmap $w, $h
$gfx = [System.Drawing.Graphics]::FromImage($bmp)
$hdc = $gfx.GetHdc()
$ok = [WinCap]::PrintWindow($hwnd, $hdc, 2)
$gfx.ReleaseHdc()
$gfx.Dispose()
if (-not $ok) { $bmp.Dispose(); throw 'PRINTWINDOW_FAILED' }
$dir = Split-Path -Parent $OutPath
if (-not (Test-Path $dir)) { New-Item -ItemType Directory -Path $dir -Force | Out-Null }
$bmp.Save($OutPath, [System.Drawing.Imaging.ImageFormat]::Png)
$bmp.Dispose()
"FRAME_OK path=$OutPath w=$w h=$h desktop=$deskName"
