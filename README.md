<p align="center">
  <img src="assets/logo.png" alt="Pumbo logo" width="160">
</p>

<h1 align="center">PumboBans</h1>

<p align="center">Bans, mutes and warnings for Pumpkin servers and PumboProx networks.</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0-blue" alt="License: GPL-3.0"></a>
  <img src="https://img.shields.io/badge/built%20with-Rust-orange?logo=rust" alt="Built with Rust">
  <img src="https://img.shields.io/badge/plugin-WebAssembly-654FF0?logo=webassembly&logoColor=white" alt="WebAssembly plugin">
  <a href="https://github.com/Pumpkin-MC/Pumpkin"><img src="https://img.shields.io/badge/Pumpkin-0.3.0%20%2826.4%29-F28C28" alt="Pumpkin 0.3.0 (26.4)"></a>
  <a href="https://github.com/PumboMC/PumboProx"><img src="https://img.shields.io/badge/PumboProx-supported-62B47A" alt="PumboProx: supported"></a>
  <img src="https://img.shields.io/badge/status-beta-yellow" alt="Status: beta">
</p>

> [!NOTE]
> PumboBans is still in beta.

<p align="center">
  <img src="assets/screens/help.png" alt="/pb help: the punishment commands">
</p>

## Pumpkin versions

Each Pumpkin release loads only its own file:

- Pumpkin 0.3.0+26.4-26.70: `PumboBans-v<version>-for-Pumpkin-0.3.0.wasm`, or the file on the Pumpkin market

The files are in the [latest release](https://github.com/PumboMC/PumboBans/releases/latest). Files for Pumpkin 0.2.2, 0.2.1, 0.2.0 and 0.1.0-dev are in PumboBans 0.1.4-beta and earlier.

Installation: [the steps](docs/installation.md) for PumboProx and for Pumpkin, with two lines for `pumpkin.toml` that hosting panels need.

## Project Pages

- [Screenshots](docs/screenshots.md)
- [Features](docs/features.md)
- [Installation](docs/installation.md)
- [Configuration](docs/configuration.md)
- [Commands](docs/commands.md)
- [Changelog](CHANGELOG.md)

## Development

- For plugin developers: [on Pumpkin](plugins/pumbo-bans-pumpkin/README.md#for-other-plugins), [on PumboProx](plugins/pumbo-bans-prox/README.md#for-other-plugins)
- [Contributing](CONTRIBUTING.md)
- [Bug reports](https://github.com/PumboMC/PumboBans/issues)
- [Security](SECURITY.md)
- [Releases](https://github.com/PumboMC/PumboBans/releases)

## Networks

Running more than one server? [PumboProx](https://github.com/PumboMC/PumboProx) is the proxy for Pumpkin networks, with plugins in WebAssembly. PumboBans runs on it too: one ban covers the whole network, or just the server you name.

## License

PumboBans (the core and both builds) is licensed under the [GNU General Public License v3.0](LICENSE). The shared library for Pumbo plugins (`pumbo-common`) is dual-licensed under MIT and Apache-2.0.

PumboBans is not affiliated with Mojang, Microsoft or the Pumpkin project.
