# Record a video of the godot/bpm tap-tempo app on Windows.
#
# Launches the project in the Godot editor binary and sends Space taps
# at a configurable BPM via WScript.Shell SendKeys.
#
# Two capture modes:
#   obs      (default) OBS Studio records the app window (Window Capture)
#            plus Desktop Audio, producing an MKV that is remuxed to
#            H.264/AAC MP4. Requires the "bpm-rec" OBS scene collection
#            and profile (created under %APPDATA%\obs-studio\basic\).
#            The collection's window string targets the window title
#            "BPM Tapper (DEBUG)" — i.e. running via the editor binary.
#   gdigrab  ffmpeg gdigrab screen capture cropped to the app window.
#            Video only, no audio. Output is H.264 MP4 directly.
#
# Prerequisites:
#   - Godot 4.8 Windows binary (default C:\Godot_v4.8-stable_win64.exe\
#     Godot_v4.8-stable_win64.exe; override with -GodotExe)
#   - ffmpeg on PATH (winget install Gyan.FFmpeg) or at the default
#     winget location (override with -FfmpegExe); used for remux in obs
#     mode and as the capture device in gdigrab mode
#   - OBS Studio installed (obs mode only; override with -ObsExe)
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/record-bpm-video.ps1
#   ... -RecordSeconds 60 -Bpm 140 -Output recordings/bpm_140.mp4
#   ... -Mode gdigrab   # video-only fallback, no OBS needed
param(
    [ValidateSet('obs','gdigrab')]
    [string]$Mode = 'obs',
    [string]$GodotExe = 'C:\Godot_v4.8-stable_win64.exe\Godot_v4.8-stable_win64.exe',
    [string]$ObsExe = 'C:\Program Files\obs-studio\bin\64bit\obs64.exe',
    [string]$FfmpegExe = '',
    [string]$ObsCollection = 'bpm-rec',
    [string]$ObsProfile = 'bpm-rec',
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
if ($Mode -eq 'obs' -and -not (Test-Path $ObsExe)) { throw "obs64 not found: $ObsExe" }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Output) | Out-Null

Add-Type @"
using System;
using System.Runtime.InteropServices;
public class Win32 {
  [DllImport("user32.dll")] public static extern bool GetWindowRect(IntPtr h, out RECT r);
  public struct RECT { public int Left, Top, Right, Bottom; }
}
"@

# Launch Godot with the bpm project and wait for its window.
$proc = Start-Process -FilePath $GodotExe -ArgumentList '--path', "`"$projectDir`"" -PassThru
$hwnd = [IntPtr]::Zero
for ($i = 0; $i -lt 60 -and $hwnd -eq [IntPtr]::Zero; $i++) {
    Start-Sleep -Milliseconds 500
    $proc.Refresh()
    if ($proc.MainWindowHandle -ne 0) { $hwnd = $proc.MainWindowHandle }
}
if ($hwnd -eq [IntPtr]::Zero) { throw 'Godot window did not appear' }
Start-Sleep -Seconds 2

$rect = New-Object Win32+RECT
[Win32]::GetWindowRect($hwnd, [ref]$rect) | Out-Null
$x = $rect.Left; $y = $rect.Top
$w = ($rect.Right - $rect.Left) - ((($rect.Right - $rect.Left)) % 2)
$h = ($rect.Bottom - $rect.Top) - ((($rect.Bottom - $rect.Top)) % 2)
Write-Host "window: ${w}x${h} at (${x},${y})"

$obsProc = $null
$ffProc = $null
if ($Mode -eq 'obs') {
    # Snapshot existing MKVs so we only pick up the file this run creates.
    $recDir = Split-Path -Parent $Output
    $preMkvs = @(Get-ChildItem $recDir -Filter '*.mkv' -ErrorAction SilentlyContinue |
        Select-Object -ExpandProperty Name)
    # OBS records to <FilePath>/<timestamp>.mkv; it finalizes on clean
    # exit, but MKV survives a kill, so we stop it hard and remux.
    $obsArgs = @('--collection', $ObsCollection, '--profile', $ObsProfile,
        '--startrecording', '--minimize-to-tray', '--disable-shutdown-check')
    # obs64 must run with its bin dir as cwd; otherwise it exits early.
    $obsProc = Start-Process -FilePath $ObsExe -ArgumentList $obsArgs -PassThru `
        -WorkingDirectory (Split-Path -Parent $ObsExe)
    Write-Host "obs recording started (pid $($obsProc.Id)); waiting for init"
    Start-Sleep -Seconds 10
} else {
    $ffArgs = @('-y','-hide_banner','-loglevel','warning',
        '-f','gdigrab','-framerate','30',
        '-offset_x',"$x",'-offset_y',"$y",'-video_size',"${w}x${h}",
        '-draw_mouse','0','-i','desktop',
        '-t',"$RecordSeconds",
        '-c:v','libx264','-preset','veryfast','-pix_fmt','yuv420p',
        '-movflags','+faststart', $Output)
    $ffProc = Start-Process -FilePath $FfmpegExe -ArgumentList $ffArgs -PassThru -WindowStyle Hidden
    Start-Sleep -Seconds 2
}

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
Start-Sleep -Seconds 2

if ($Mode -eq 'obs') {
    Stop-Process -Id $obsProc.Id -Force -ErrorAction SilentlyContinue
    Start-Sleep -Seconds 2
    $mkv = Get-ChildItem $recDir -Filter '*.mkv' |
        Where-Object { $preMkvs -notcontains $_.Name } |
        Sort-Object LastWriteTime -Descending | Select-Object -First 1
    if (-not $mkv) { throw 'OBS produced no .mkv file' }
    Write-Host "remuxing $($mkv.Name) -> $Output"
    & $FfmpegExe -y -hide_banner -loglevel warning -i $mkv.FullName `
        -c copy -movflags +faststart $Output
    if ($LASTEXITCODE -ne 0) { throw "ffmpeg remux failed ($LASTEXITCODE)" }
    Remove-Item $mkv.FullName -Force
} else {
    $ffProc.WaitForExit(15000) | Out-Null
    if (-not $ffProc.HasExited) { $ffProc.Kill() }
}
Stop-Process -Id $proc.Id -Force -ErrorAction SilentlyContinue

if (Test-Path $Output) {
    $size = (Get-Item $Output).Length
    Write-Host "done: $Output ($size bytes)"
} else {
    throw "output missing: $Output"
}
