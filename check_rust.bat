@echo off
echo Checking Rust installation...
echo.

echo Checking if cargo is available:
cargo --version
if %errorlevel% neq 0 (
    echo ERROR: cargo is not found in PATH
    echo Please install Rust from https://rustup.rs/
    echo.
    echo Also make sure you have Visual Studio Build Tools installed:
    echo https://visualstudio.microsoft.com/downloads/
    echo.
    pause
    exit /b 1
)

echo.
echo Checking if rustc is available:
rustc --version
if %errorlevel% neq 0 (
    echo ERROR: rustc is not found in PATH
    echo Please install Rust from https://rustup.rs/
    pause
    exit /b 1
)

echo.
echo Checking if rustup is available:
rustup --version
if %errorlevel% neq 0 (
    echo WARNING: rustup is not found in PATH
    echo This might cause issues with dependency management
)

echo.
echo Rust installation appears to be working!
echo.
echo Now you can run:
echo   cd network
echo   cargo build
echo   cargo run
echo.
pause 