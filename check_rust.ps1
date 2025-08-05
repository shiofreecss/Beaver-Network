Write-Host "Checking Rust installation..." -ForegroundColor Green
Write-Host ""

Write-Host "Checking if cargo is available:" -ForegroundColor Yellow
try {
    $cargoVersion = cargo --version
    Write-Host "✓ $cargoVersion" -ForegroundColor Green
} catch {
    Write-Host "✗ ERROR: cargo is not found in PATH" -ForegroundColor Red
    Write-Host "Please install Rust from https://rustup.rs/" -ForegroundColor Yellow
    Write-Host ""
    Write-Host "Also make sure you have Visual Studio Build Tools installed:" -ForegroundColor Yellow
    Write-Host "https://visualstudio.microsoft.com/downloads/" -ForegroundColor Yellow
    Write-Host ""
    Read-Host "Press Enter to continue"
    exit 1
}

Write-Host ""
Write-Host "Checking if rustc is available:" -ForegroundColor Yellow
try {
    $rustcVersion = rustc --version
    Write-Host "✓ $rustcVersion" -ForegroundColor Green
} catch {
    Write-Host "✗ ERROR: rustc is not found in PATH" -ForegroundColor Red
    Write-Host "Please install Rust from https://rustup.rs/" -ForegroundColor Yellow
    Read-Host "Press Enter to continue"
    exit 1
}

Write-Host ""
Write-Host "Checking if rustup is available:" -ForegroundColor Yellow
try {
    $rustupVersion = rustup --version
    Write-Host "✓ $rustupVersion" -ForegroundColor Green
} catch {
    Write-Host "⚠ WARNING: rustup is not found in PATH" -ForegroundColor Yellow
    Write-Host "This might cause issues with dependency management" -ForegroundColor Yellow
}

Write-Host ""
Write-Host "Rust installation appears to be working!" -ForegroundColor Green
Write-Host ""
Write-Host "Now you can run:" -ForegroundColor Cyan
Write-Host "  cd network" -ForegroundColor White
Write-Host "  cargo build" -ForegroundColor White
Write-Host "  cargo run" -ForegroundColor White
Write-Host ""
Read-Host "Press Enter to continue" 