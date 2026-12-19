# Record godot/marbles with Godot's built-in movie writer (--write-movie).
#
# The marbles screensaver port plays itself, so no input injection is
# needed: just render N frames at a fixed FPS, then transcode the AVI
# to H.264 MP4 with ffmpeg.
#
# Caveats: movie mode renders as fast as the GPU allows (~3x real-time
# on this machine), and Godot's AVI carries a silent audio track which
# is stripped on transcode.
#
# Usage:
#   powershell -ExecutionPolicy Bypass -File scripts/record-marbles-movie.ps1
#   ... -Frames 900 -Keys "3" -Output recordings/marbles_movie.mp4
#   (-Keys sends xdotool-style key names once after startup via
#   SendKeys; e.g. "3" selects the "lots" pin layout -- see
#   godot/marbles/README.MD for the full key table.)
param(
    [string]$GodotExe = 'C:\Godot_v4.8-stable_win64.exe\Godot_v4.8-stable_win64.exe',
    [string]$FfmpegExe = '',
    [int]$Frames = 900,          # frames at 30fps -> ~30s of video
    [int]$Fps = 30,
    [string]$Keys = '',          # optional keys to send once, space-separated
    [string]$Output = ''
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$projectDir = Join-Path $repoRoot 'godot\marbles'
if (-not $Output) { $Output = Join-Path $repoRoot 'recordings\marbles_movie.mp4' }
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

# Wait for the window, optionally send keys once, then let it render.
$ws = New-Object -ComObject WScript.Shell
$activated = $false
while (-not $proc.HasExited) {
    $proc.Refresh()
    if (-not $activated -and $proc.MainWindowHandle -ne 0) {
        Start-Sleep -Seconds 2
        $ws.AppActivate('Marbles') | Out-Null
        foreach ($key in ($Keys -split ' ' | Where-Object { $_ })) {
            Start-Sleep -Milliseconds 300
            $ws.SendKeys($key)
        }
        $activated = $true
    }
    Start-Sleep -Milliseconds 200
}
$proc.WaitForExit()
Write-Host "godot exited (code $($proc.ExitCode))"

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
