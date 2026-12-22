# SaifCord V2

**A lightweight native desktop chat client.**

SaifCord is an independent Rust desktop application. The first UI foundation uses **egui/eframe** and targets Windows first.

## Current build

This repository contains the first egui application shell:

- SaifCord name, dark visual identity, and application icon.
- Server rail and navigation.
- Chat channel layout with a local message composer.
- Friends and settings screens.
- Adjustable message text size, compact spacing, and timestamp visibility.
- Opt-in startup tracing.

The current chat is a local UI preview. It does not sign in, connect to a chat service, or send network messages yet. Those capabilities require a separate, carefully tested service layer.

## Architecture direction

- `src/main.rs`: native window creation and process lifecycle.
- `src/app.rs`: egui application state and views.
- `src/config.rs`: visual constants and app metadata.
- `src/diagnostics.rs`: optional startup measurements.
- `assets/saifcord-mark.svg`: source logo.
- `docs/architecture.md`: planned service boundaries.
- `docs/performance.md`: measurement protocol.

The UI stays separate from networking and persistence. Future services will communicate with the UI through typed commands and events; network work must never block the rendering thread.

## Build on Windows

Install the stable Rust toolchain and Visual Studio C++ build tools, then run:

~~~powershell
cargo fmt --all -- --check
cargo check
cargo run
~~~

For an optimized build:

~~~powershell
cargo build --release
~~~

## Startup tracing

~~~powershell
$env:SAIFCORD_STARTUP_TRACE = "1"
cargo run
~~~

Tracing is disabled by default. See [docs/performance.md](docs/performance.md).

## Technology

- Rust
- [egui](https://github.com/emilk/egui)
- [eframe](https://github.com/emilk/egui/tree/master/crates/eframe)

Performance goals are not claims. Record actual startup, idle memory, and responsiveness on target Windows hardware before publishing numbers.
