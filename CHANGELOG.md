# Changelog

All notable changes to PumboBans, one section per release. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/).

## [Unreleased]

### Added

- `commands.aliases` in the config: the short commands for `/pumbobans` (default `[pb]`), on Pumpkin and on PumboProx.
- `colors` in the config: PumboBans' colours in chat; the colours of punishments stay.

### Changed

- Runs on Pumpkin 0.3.0 (Minecraft 26.4), where the commands complete on Tab again; files for older Pumpkin releases stay in 0.1.4-beta and earlier.
- New chat look in PumboBans' own colours, the one every Pumbo plugin has: the help is one panel per page, punishments on the first, looking up and administration on the second; every line of a panel starts with the `[PB]` tag, as in PumboPerms, and a reply or staff notification of one line starts with a dot, like a message to a player; a long line goes on under its text. A command word has the colour of its punishment, and a click types the short command (`/ban `).
- A punishment line for staff has a strip in the colour of the punishment after its dot: `• ▌ Admin banned Steve for 7 days · griefing · #42`. Only lifting is green; a click shows the punishment and the tooltip has its details.
- A punished player sees short lines that start with a dot in the colour of the punishment (or the server's own `prefix`, empty by default); a warning shows the active warnings as squares up to the next step. The ban screen has the colours of PumboBans.
- History, active bans and mutes, warnings, staff history and accounts on one address are tables: the strip, number, kind, reason and state stand in columns, a punishment in force is white with its state in its colour, past ones are grey, and a click on a row shows the punishment. The pages are in the bottom bar.
- `/pb info` shows one punishment as a card with a meter of the time left; the row of the player opens the history and the row of the meter types the command that lifts it.
- `/checkban` is one panel with a ban, a mute and the warnings, always in this order; the warnings as squares up to the next step and what that step brings.
- The busy messages come from the message files on Pumpkin too, also in Polish.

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

[0.1.4-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.3-beta...v0.1.4-beta
[0.1.3-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.2-beta...v0.1.3-beta
[0.1.2-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.1-beta...v0.1.2-beta
[0.1.1-beta]: https://github.com/PumboMC/PumboBans/compare/v0.1.0-beta.1...v0.1.1-beta
[0.1.0-beta.1]: https://github.com/PumboMC/PumboBans/releases/tag/v0.1.0-beta.1
