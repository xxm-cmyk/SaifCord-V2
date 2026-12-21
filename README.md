# SaifCord V2

**Arabic-first. Independent by design.**

SaifCord V2 is the next-generation SaifCord project. It is being built as an independent codebase, with a clean architecture and a first-class Arabic experience.

## Project principles

- **Arabic first:** Arabic (Saudi Arabia) is the default locale and uses right-to-left layout.
- **Real bidirectional support:** English (United Kingdom) uses left-to-right layout. Mixed Arabic, English, numbers, and URLs must remain readable.
- **Independent foundation:** V2 must not require V1, Equicord, Vencord, or Esharq at runtime.
- **Selective migration:** useful V1 ideas and original SaifCord work may be reviewed and reimplemented where appropriate. Dependencies and inherited code are not copied blindly.
- **Small, reviewable changes:** each subsystem should have a clear boundary and tests before it becomes a product feature.

## Current status

This repository currently contains the initial project foundation and localization/direction layer. It is not yet a usable Discord client.

## Requirements

- Node.js 22 or newer
- pnpm

## Development

```bash
pnpm install
pnpm check
```

## Localization

The default locale is `ar-SA`. Use `setLocale()` from `src/i18n` to apply a locale to the document root. The locale application updates the document language, writing direction, and locale data attribute together.

Do not hardcode user-facing strings in future UI components. Add them to the locale dictionaries instead.

## Repository structure

```text
src/
  core/       Application-level configuration
  i18n/       Locale types, dictionaries, and direction handling
  styles/     Global direction and bidirectional text rules
```

## License and third-party notices

The licensing and third-party notice strategy will be finalized before any V1-derived or upstream-derived code is migrated. No upstream code is assumed to be part of this repository.
