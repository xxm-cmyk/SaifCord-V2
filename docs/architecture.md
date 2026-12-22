# SaifCord V2 architecture

SaifCord is an independent native desktop application built with Rust and egui/eframe.

## Current modules

- `main.rs`: process entry, native window options, and application lifecycle.
- `app.rs`: UI state, navigation, chat preview, friends, and settings.
- `config.rs`: application identity and visual constants.
- `diagnostics.rs`: opt-in startup milestones.

## Target boundaries

The UI is responsible only for rendering and user interaction. It must not perform blocking network requests or disk operations.

Planned service boundaries:

- **Core state:** normalized users, servers, channels, messages, unread state, and connection state.
- **Network backend:** asynchronous connection lifecycle, API requests, gateway events, retries, and rate-limit coordination.
- **Storage:** versioned account-scoped cache and preferences.
- **UI:** egui views that send typed commands and consume typed events.
- **Platform:** Windows notifications, secure credential storage, and application integration behind small interfaces.

A background runtime should own network activity. The UI should communicate through bounded command/event channels and apply received state changes on the UI thread. Avoid unbounded queues for high-volume events.

## Data loading strategy

1. Load a small local account snapshot.
2. Render the cached shell immediately.
3. Start the connection service outside the UI thread.
4. Apply fresh gateway/API updates as events arrive.
5. Fetch message history only for visible or explicitly requested channels.
6. Keep bounded in-memory message windows and persist a limited recent cache.

No account credentials are stored by the current preview. Authentication and secure persistence must be designed before live sign-in is implemented.

## Performance constraints

- Keep the first render independent of network availability.
- Avoid continuous repaint when nothing changes.
- Bound message and event queues.
- Defer image decoding and large history loads.
- Measure release builds on target hardware.
