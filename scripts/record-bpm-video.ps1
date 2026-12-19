# Record a video of the godot/bpm tap-tempo app on Windows.
#
# Launches the project in the Godot editor binary, crops an ffmpeg
# gdigrab (screen) capture to the app window, sends Space taps at
# ~120 BPM via WScript.Shell SendKeys, and writes an H.264 MP4 to
# recordings/bpm_gameplay.mp4 (gitignored).
#
# Prerequisites:
#   - Godot 4.8 Windows binary (default C:\Godot_v4.8-stable_win64.exe\
#     Godot_v4.8-stable_win64.exe; override with -GodotExe)
#   - ffmpeg on PATH (winget install Gyan.FFmpeg) or at the default
#     winget location (override with -FfmpegExe)
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/record-bpm-video.ps1
#   ... -RecordSeconds 60 -Bpm 140 -Output recordings/bpm_140.mp4
param(
    [string]$GodotExe = 'C:\Godot_v4.8-stable_win64.exe\Godot_v4.8-stable_win64.exe',
    [string]$FfmpegExe = '',
    [int]$RecordSeconds = 22,
    [double]$Bpm = 120,
    [string]$Output = ''
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$projectDir = Join-Path $repoRoot 'godot\bpm'
if (-not $Output) { $Output = Join-Path $repoRoot 'recordings\bpm_gameplay.mp4' }

if (-not $FfmpegExe) {
    $cmd = Get-Command ffmpeg -ErrorAction SilentlyContinue
    if ($cmd) { $FfmpegExe = $cmd.Source }
    else {
        $FfmpegExe = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\Gyan.FFmpeg_Microsoft.Winget.Source_8wekyb3d8bbwe\ffmpeg-9.1-full_build\bin\ffmpeg.exe"
    }
}
if (-not (Test-Path $FfmpegExe)) { throw "ffmpeg not found: $FfmpegExe" }
if (-not (Test-Path $GodotExe)) { throw "godot not found: $GodotExe" }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Output) | Out-Null

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Win32 {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  public struct RECT { public int Left, Top, Right, Bottom; }
}
"@

# Launch Godot with the bpm project.
$proc = Start-Process -FilePath $GodotExe -ArgumentList '--path', "`"$projectDir`"" -PassThru

# Wait for the main window handle.
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 60 -and $hwnd -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    $proc.Refresh()
    if ($proc.MainWindowHandle -ne 0) { $hwnd = $proc.MainWindowHandle }
}
if ($hwnd -eq [IntPtr]::Zero) { throw 'Godot window did not appear' }
Start-Sleep -Seconds 2

# Window rect for the ffmpeg crop; round down to even dims (yuv420p).
$rect = New-Object Win32+RECT
[Win32]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
$x = $rect.Left; $y = $rect.Top
$w = ($rect.Right - $rect.Left) - ((($rect.Right - $rect.Left)) % 2)
$h = ($rect.Bottom - $rect.Top) - ((($rect.Bottom - $rect.Top)) % 2)
Write-Host "window: ${w}x${h} at (${x},${y})"

# ffmpeg gdigrab cropped to the window; -t finalizes the file itself.
$ffArgs = @('-y','-hide_banner','-loglevel','warning',
    '-f','gdigrab','-framerate','30',
    '-offset_x',"$x",'-offset_y',"$y",'-video_size',"${w}x${h}",
    '-draw_mouse','0','-i','desktop',
    '-t',"$RecordSeconds",
    '-c:v','libx264','-preset','veryfast','-pix_fmt','yuv420p',
    '-movflags','+faststart', $Output)
$ff = Start-Process -FilePath $FfmpegExe -ArgumentList $ffArgs -PassThru -WindowStyle Hidden
Start-Sleep -Seconds 2

# Focus the window and tap Space at the requested BPM until near the end.
$ws = New-Object -ComObject WScript.Shell
$tapMs = [int](60000 / $Bpm)
$sw = [Diagnostics.Stopwatch]::StartNew()
$tapCount = 0
while ($sw.Elapsed.TotalSeconds -lt ($RecordSeconds - 3)) {
    if ($ws.AppActivate('BPM Tapper')) {
        Start-Sleep -Milliseconds 60
        $ws.SendKeys(' ')
        $tapCount++
    } else {
        Write-Host 'warning: AppActivate failed'
    }
    Start-Sleep -Milliseconds ($tapMs - 60)
}
Write-Host "sent $tapCount taps at ~$Bpm BPM"

$ff.WaitForExit(15000) | Out-Null
if (-not $ff.HasExited) { $ff.Kill() }
Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue

if (Test-Path $Output) {
    $size = (Get-Item $Output).Length
    Write-Host "done: $Output ($size bytes)"
} else {
    throw "output missing: $Output"
}
