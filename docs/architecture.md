# SaifCord V2 architecture

SaifCord V2 is being built as an independent native desktop application.

## Current modules

- `main.rs`: process entry and GPUI window lifecycle.
- `app.rs`: root GPUI view.
- `config.rs`: compile-time constants used by the initial shell.
- `diagnostics.rs`: opt-in startup milestones. Disabled by default.

## Boundaries

The initial UI must not perform network requests, disk scans, plugin discovery,
or update checks. Those responsibilities belong in future services and must be
started only when needed.

Future modules should keep these boundaries:

- UI: rendering and user interaction.
- Services: asynchronous network and application operations.
- Storage: explicit, versioned local persistence.
- Platform: Windows-specific integration behind small interfaces.

Do not add a dependency until a concrete feature needs it. Prefer the Rust standard
library for small internal utilities.
