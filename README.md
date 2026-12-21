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

The repository now contains the first native GPUI window. This is a foundation only, not a functional Discord client yet.

## Requirements

- Rust stable via rustup.
- Windows MSVC C++ Build Tools and a Windows 10/11 SDK.
- A graphics driver supporting Direct3D 11.

## Build on Windows

Open **Developer PowerShell for Visual Studio** in the repository folder, then run:

```powershell
rustup update stable
rustup target add x86_64-pc-windows-msvc
cargo check
cargo run
```

The first build downloads GPUI and its Rust dependencies and compiles them. It can take noticeably longer than later builds.

## Main technology

- [Rust](https://www.rust-lang.org/)
- [GPUI](https://gpui.rs/)
- [Official GPUI repository](https://github.com/zed-industries/gpui)

GPUI is pre-1.0 and can introduce breaking changes. Keep `gpui` and `gpui_platform` versions aligned and update them together.

## License and third-party notices

SaifCord V2's own license and third-party notice strategy will be finalized before distribution. GPUI is licensed under Apache-2.0; see its upstream repository for its notices and bundled asset licenses.
