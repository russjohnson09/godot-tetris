# PowerShell script to install Rust via rustup

Write-Host "Installing Rust..." -ForegroundColor Green

# Download rustup installer
$installer = "$env:TEMP\win-rustup.exe"
Invoke-WebRequest -Uri 'https://win.rustup.rs' -OutFile $installer -UseBasicParsing

# Run rustup with auto-update enabled
Write-Host "Starting rustup installation..." -ForegroundColor Green
& $installer -y --default-toolchain stable --modify-path

Write-Host "Rust installation complete!" -ForegroundColor Green

# Verify installation
Write-Host "Verifying Rust installation..." -ForegroundColor Green
$env:Path = $env:TEMP + ";" + $env:LocalAppData + "\rustup\toolchains\...\bin" + [System.IO.Path]::Separator + $env:Path

$result = & cargo --version 2>&1
if ($LASTEXITCODE -eq 0) {
    Write-Host "Success!" -ForegroundColor Green
    Write-Host $result -ForegroundColor Gray
} else {
    Write-Host "Error installing Rust. Check logs above." -ForegroundColor Red
}
