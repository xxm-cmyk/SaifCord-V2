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

The repository contains a modular GPUI application shell, compile-time configuration,
and opt-in startup tracing. It is still a development foundation, not a functional
Discord client. The end-user EXE installer is a separate future deliverable.

## Architecture

- `src/main.rs`: process entry and window lifecycle.
- `src/app.rs`: root GPUI view.
- `src/config.rs`: dependency-free compile-time settings.
- `src/diagnostics.rs`: optional startup milestones.
- `docs/architecture.md`: module boundaries and design constraints.
- `docs/performance.md`: repeatable measurement protocol.

## Development setup on Windows

1. Install Git and clone this repository, or download the repository ZIP and extract it.
2. Open PowerShell in the extracted repository folder.
3. Run:

```powershell
Set-ExecutionPolicy -Scope Process Bypass
.\scripts\setup.ps1
```

The development setup script downloads Rust Stable if it is missing, installs the MSVC
Rust target, offers to download Microsoft's C++ Build Tools and recommended Windows SDK
components, then runs cargo fetch to download GPUI and Rust dependencies.

The C++ Build Tools download is large and requires administrator approval. It is needed
to compile GPUI on Windows. These are developer build tools, not requirements that the
final end-user installer should ask users to install.

After setup, open **Developer PowerShell for Visual Studio** and run:

```powershell
cargo fmt --all -- --check
cargo check
cargo run
```

## Startup tracing

Tracing is disabled by default. To print startup milestones during development:

```powershell
$env:SAIFCORD_STARTUP_TRACE = "1"
cargo run
```

See [docs/performance.md](docs/performance.md) for what each milestone means and how
to collect comparable measurements. These timestamps do not claim compositor-visible
or interactive startup time.

## Release build

```powershell
cargo build --release
```

The release profile favors a smaller binary. Actual size and performance must be
measured from the resulting build on the target machine.

## Main technology

- [Rust](https://www.rust-lang.org/)
- [GPUI](https://gpui.rs/)
- [GPUI installation guide](https://gpui.rs/docs/installation/)
- [GPUI Windows requirements](https://gpui.rs/docs/platforms/windows/)

GPUI is pre-1.0 and can introduce breaking changes. Keep gpui and gpui_platform
versions aligned and upgrade them together.

## License and third-party notices

SaifCord V2's own license and third-party notice strategy will be finalized before
distribution. GPUI is licensed under Apache-2.0; see its upstream repository for its
notices and bundled asset licenses.
