# SaifCord V2

**Native. Lightweight by design. Arabic-ready.**

SaifCord V2 is an independent desktop application built with **Rust + GPUI**. It is a clean rebuild, not a continuation of the V1 web/Electron codebase.

## Project direction

- Native Rust application with GPUI for the desktop interface.
- Windows is the first development target.
- Keep the startup path small and defer optional work.
- Measure startup time and memory use instead of making unverified performance claims.
- Add Arabic (Saudi Arabia, RTL) and English (United Kingdom, LTR) during the language phase.
- Keep the standalone application independent from any optional Phoenix integration.
- Plugins and themes are planned after the first stable release, not part of the initial shell.

## Current status

The repository contains the first native GPUI window and a Windows setup script. This is a development foundation, not a functional Discord client.

## Automatic setup on Windows

1. Install Git and clone this repository, or download the repository ZIP and extract it.
2. Open PowerShell in the extracted repository folder.
3. Run:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\scripts\setup.ps1
```

The setup script downloads Rust Stable if it is missing, installs the MSVC Rust target, offers to download Microsoft's C++ Build Tools and recommended Windows SDK components, then runs cargo fetch to download GPUI and all Rust dependencies.

The C++ Build Tools download is large and requires administrator approval. It is needed to compile GPUI on Windows. If you skip it, Rust dependencies can still be downloaded, but the app cannot be compiled until the tools are installed.

After setup, open **Developer PowerShell for Visual Studio** and run:

```powershell
cargo check
cargo run
```

Run setup again whenever you want to refresh the Rust toolchain and fetch dependencies. Cargo reuses its local download cache.

## Main technology

- [Rust](https://www.rust-lang.org/)
- [GPUI](https://gpui.rs/)
- [GPUI installation guide](https://gpui.rs/docs/installation/)
- [GPUI Windows requirements](https://gpui.rs/docs/platforms/windows/)

GPUI is pre-1.0 and can introduce breaking changes. Keep gpui and gpui_platform versions aligned and upgrade them together.

## License and third-party notices

SaifCord V2's own license and third-party notice strategy will be finalized before distribution. GPUI is licensed under Apache-2.0; see its upstream repository for its notices and bundled asset licenses.
