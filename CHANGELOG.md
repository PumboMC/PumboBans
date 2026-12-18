# Changelog

All notable changes to PumboBans, one section per release. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [0.1.5-beta] - 2026-12-18

### Added

- `commands.aliases` in the config: the short commands for `/pumbobans` (default `[pb]`).
- `colors` in the config: PumboBans' colours in chat. The colours of punishments stay.

### Changed

- Runs on Pumpkin 0.3.0 (Minecraft 26.4), where the commands complete on Tab again; files for older Pumpkin releases stay in 0.1.4-beta and earlier.
- New chat look in PumboBans' own colours, as in PumboPerms: every line of a panel starts with `[PB]`, and a reply of one line starts with a dot.
- The help has two pages: punishments, then looking up and administration. Each command has the colour of its punishment, and a click types it.
- Staff see a punishment as one line with a strip in its colour; a click shows the punishment.
- History, ban and mute lists, warnings, staff history and `/alts` are tables. `/pb info` is a card with the time left, and `/checkban` is one panel.
- A punished player sees short lines with a dot in the colour of the punishment. The ban screen has PumboBans' colours.

## [0.1.4-beta] - 2026-11-11

### Fixed

- Pumpkin 0.2.2 crashing when a player types an argument of a PumboBans command (on 0.2.2 Tab no longer completes player names).

### Changed

- Release files are named after the Pumpkin releases they load on, for example `PumboBans-v0.1.4-beta-for-Pumpkin-0.2.1-and-0.2.2.wasm`; one file serves Pumpkin 0.2.1 and 0.2.2.

## [0.1.3-beta] - 2026-10-30

### Changed

- Builds for Pumpkin 0.2.1 (Minecraft 26.3).
- Pumpkin 0.2.0 has its own file, `PumboBans-Pumpkin-0.2.0-0.1.3-beta.wasm`.
- `/pumbobans version` and the load line name the Pumpkin release the file is for.
- Faster first start after a crash.
- The database cache takes at most 16 MiB instead of 1 GiB.

## [0.1.2-beta] - 2026-10-09

No changes in PumboBans; released with PumboPerms 0.1.2-beta.

## [0.1.1-beta] - 2026-10-09

### Fixed

- Help pages: the page number works again (`/pb help 2`, the ▶ arrow).

## [0.1.0-beta.1] - 2026-10-09

First public beta.

[0.1.5-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.4-beta...v0.1.5-beta
[0.1.4-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.3-beta...v0.1.4-beta
[0.1.3-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.2-beta...v0.1.3-beta
[0.1.2-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.1-beta...v0.1.2-beta
[0.1.1-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.0-beta.1...v0.1.1-beta
[0.1.0-beta.1]: https://github.com/PumboMC/PumboBans/releases/tag/v0.1.0-beta.1
