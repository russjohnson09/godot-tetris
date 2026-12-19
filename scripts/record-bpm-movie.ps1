# Record godot/bpm with Godot's built-in movie writer (--write-movie).
#
# Renders the project to an .avi at a fixed FPS, sends Space taps via
# WScript.Shell SendKeys while it renders, then transcodes to H.264
# MP4 with ffmpeg. Video only -- Godot's movie writer does not capture
# audio (use record-bpm-video.ps1 -Mode obs for sound).
#
# Caveats: movie mode renders as fast as the GPU allows (~3x real-time
# on this machine), while the BPM tracker uses wall-clock time, so the
# on-screen BPM will not match the apparent tap rate in the video.
# It's a look-and-feel capture, not a faithful recording.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/record-bpm-movie.ps1
#   ... -Frames 900 -Bpm 120 -Output recordings/bpm_movie.mp4
param(
    [string]$GodotExe = 'C:\Godot_v4.8-stable_win64.exe\Godot_v4.8-stable_win64.exe',
    [string]$FfmpegExe = '',
    [int]$Frames = 900,          # frames at 30fps -> ~30s of video
    [int]$Fps = 30,
    [double]$Bpm = 120,
    [string]$Output = ''
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$projectDir = Join-Path $repoRoot 'godot\bpm'
if (-not $Output) { $Output = Join-Path $repoRoot 'recordings\bpm_movie.mp4' }
elseif (-not [IO.Path]::IsPathRooted($Output)) {
    $Output = Join-Path $repoRoot $Output
}

if (-not $FfmpegExe) {
    $cmd = Get-Command ffmpeg -ErrorAction SilentlyContinue
    if ($cmd) { $FfmpegExe = $cmd.Source }
    else {
        $FfmpegExe = "$env:LOCALAPPDATA\Microsoft\WinGet\Packages\Gyan.FFmpeg_Microsoft.Winget.Source_8wekyb3d8bbwe\ffmpeg-9.1-full_build\bin\ffmpeg.exe"
    }
}
if (-not (Test-Path $GodotExe)) { throw "godot not found: $GodotExe" }
New-Item -ItemType Directory -Force -Path (Split-Path -Parent $Output) | Out-Null

$avi = [IO.Path]::ChangeExtension([IO.Path]::GetFullPath($Output), '.avi')
Remove-Item $avi -Force -ErrorAction SilentlyContinue

# --write-movie implies fixed-fps; --quit-after bounds the frame count.
$proc = Start-Process -FilePath $GodotExe -PassThru -ArgumentList @(
    '--path', "`"$projectDir`"",
    '--write-movie', "`"$avi`"",
    '--fixed-fps', "$Fps",
    '--quit-after', "$Frames"
)

# Wait for the window, then tap until the render finishes. Movie mode
# runs faster than real time, so the loop is bounded by process exit,
# not wall-clock seconds.
$ws = New-Object -ComObject WScript.Shell
$tapMs = [int](60000 / $Bpm)
$tapCount = 0
$activated = $false
while (-not $proc.HasExited) {
    $proc.Refresh()
    if (-not $activated -and $proc.MainWindowHandle -ne 0) {
        Start-Sleep -Seconds 2
        $ws.AppActivate('BPM Tapper') | Out-Null
        $activated = $true
    }
    if ($activated) {
        $ws.SendKeys(' ')
        $tapCount++
    }
    Start-Sleep -Milliseconds $tapMs
}
$proc.WaitForExit()
Write-Host "godot exited (code $($proc.ExitCode)); sent $tapCount taps"

if (-not (Test-Path $avi)) { throw "movie not written: $avi" }

# Transcode AVI -> MP4 (H.264/yuv420p for compatibility). The AVI's
# audio track is always silent, so drop it.
& $FfmpegExe -y -hide_banner -loglevel warning -i $avi `
    -an -c:v libx264 -preset veryfast -pix_fmt yuv420p -movflags +faststart $Output
if ($LASTEXITCODE -ne 0) { throw "ffmpeg transcode failed ($LASTEXITCODE)" }
Remove-Item $avi -Force

if (Test-Path $Output) {
    $size = (Get-Item $Output).Length
    Write-Host "done: $Output ($size bytes)"
} else {
    throw "output missing: $Output"
}
