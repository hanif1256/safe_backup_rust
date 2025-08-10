# SafeBackup (Rust Implementation)

A secure backup, restore, and delete utility reimplemented in Rust to address vulnerabilities in the original C++ version.

## Features
- Secure file operations with path validation and traversal prevention
- Input sanitisation and filename restrictions
- Logging of all operations with timestamps
- Prevention of overwrites using `File::create_new`
- Tested against valid and malicious inputs

## Requirements
- Rust (latest stable) — install via [https://rustup.rs](https://rustup.rs)
- Git for version control

## Build & Run
```bash
git clone https://github.com/<your-username>/safe_backup_rust.git
cd safe_backup_rust
cargo build --release
./target/release/safe_backup
