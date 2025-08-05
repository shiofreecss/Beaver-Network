fn main() {
    println!("cargo:rerun-if-changed=src/");
    println!("cargo:rerun-if-changed=Cargo.toml");
    
    // This build script ensures the project compiles correctly
    // and can be used to add any build-time configuration if needed
} 