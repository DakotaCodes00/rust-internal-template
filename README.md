# rust_internal — Windows injectable DLL (Rust)

Short, well-documented starter for building an injectable Windows DLL in Rust that spawns a background thread on load. Intended as a learning/reference project for using the windows crate and keeping unsafe code small and auditable.

## Features
- `cdylib` crate (DLL) entry point (`DllMain`).
- Spawns a dedicated thread on `DLL_PROCESS_ATTACH` to avoid doing heavy work inside `DllMain`.
- Thread loops and exits when `Esc` is pressed; shows a MessageBox on exit to verify injection.
- Minimal, commented unsafe surface suitable for study and extension.

## Files
- `Cargo.toml` — dependency and crate metadata (`cdylib`, `windows` crate).
- `src/lib.rs` — DLL entry code and thread routine with comments.

## Requirements
- Rust toolchain (stable; 1.70+ recommended).
- windows crate (configured in Cargo.toml).
- Windows 10/11 development environment for building and testing DLLs.
- An injector (not provided). Use your own tool responsibly and only on processes you own or have permission to test.

## Build
Release build produces a DLL in target/release.

- Install Rust and the windows target toolchain if needed.
- Build:
  ```
  cargo build --release
  ```
- Output:
    - target/release/rust_internal.dll

## Usage / Testing
- Use a DLL injector to inject the produced DLL into a target process (for testing, choose a harmless process you control).
- After injection, press the `Esc` key in the target process to trigger the MessageBox and cause the injected thread to call `FreeLibraryAndExitThread`.

## Safety & Design Notes
- `DllMain` performs minimal work: only creates a thread and closes the handle. Heavy work happens in the spawned thread to avoid loader lock issues.
- The minimal unsafe surface is in:
    - the exported `DllMain` function (`extern "system"`, `no_mangle`), and
    - the MainThread entry point (`extern "system"`).
- Follow these rules when extending:
    - Keep unsafe code isolated and small.
    - Document invariants using Safety comments for each unsafe function.
    - Prefer safe wrappers around unsafe helpers.
    - Avoid complex allocations, synchronization, or loading additional DLLs inside `DllMain`.

## Legal and Ethical Notice
This repository is provided for educational purposes only. Do not use this code to cheat online or in multiplayer games, to violate software terms of service, or to perform unauthorized actions on systems you do not own or have permission to test. The author and repository owner are not responsible for misuse.

