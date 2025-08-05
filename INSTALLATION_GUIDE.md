# Beaver Network Installation Guide for Windows

## Prerequisites

### 1. Install Visual Studio Build Tools
Rust requires Microsoft C++ build tools for compilation on Windows.

**Option A: Download from Microsoft**
- Go to: https://visualstudio.microsoft.com/downloads/
- Download "Build Tools for Visual Studio 2022"
- Run the installer
- **Important**: Check "Desktop development with C++" during installation
- If your locale is not English, also check "English Language Pack"

**Option B: Using winget (if available)**
```cmd
winget install Microsoft.VisualStudio.2022.BuildTools
```

### 2. Install Rust

**Option A: Using rustup (Recommended)**
- Go to: https://rustup.rs/
- Download the Windows installer
- Run the installer and follow the prompts
- Choose option 1 (default installation)

**Option B: Using winget (if available)**
```cmd
winget install Rustlang.Rust.MSVC
```

### 3. Verify Installation

After installation, **restart your command prompt** and run:

```cmd
# Check if cargo is available
cargo --version

# Check if rustc is available  
rustc --version

# Check if rustup is available
rustup --version
```

You can also use the provided scripts:
```cmd
# Using batch file
check_rust.bat

# Using PowerShell
powershell -ExecutionPolicy Bypass -File check_rust.ps1
```

## Building and Running the Beaver Network

Once Rust is installed, you can build and run the network:

### 1. Build the Project
```cmd
cd network
cargo build
```

### 2. Run the Network
```cmd
# Run in development mode
cargo run -- --dev

# Run with custom config
cargo run -- --config config.toml

# Run as validator
cargo run -- --validator
```

### 3. Available Command Line Options
```cmd
cargo run -- --help
```

Options include:
- `--config <FILE>`: Path to configuration file
- `--dev`: Run in development mode
- `--validator`: Run as a validator node

## Troubleshooting

### Common Issues

**1. "cargo is not recognized"**
- Make sure Rust is installed: https://rustup.rs/
- Restart your command prompt after installation
- Check if Rust is in your PATH

**2. "Microsoft C++ build tools not found"**
- Install Visual Studio Build Tools
- Make sure "Desktop development with C++" is selected

**3. Build errors related to dependencies**
- Run `cargo clean` and try again
- Make sure you have internet connection for downloading dependencies

**4. Permission errors**
- Run command prompt as Administrator
- Check Windows Defender/firewall settings

### Getting Help

If you encounter issues:
1. Run the check scripts: `check_rust.bat` or `check_rust.ps1`
2. Check the error messages for specific guidance
3. Ensure all prerequisites are installed
4. Restart your command prompt after installation

## Next Steps

Once the network is running:
1. Check the API documentation in `README.md`
2. Explore the configuration options in `config.toml`
3. Test the network functionality using the REST API
4. Review the architecture documentation in the `docs/` folder 