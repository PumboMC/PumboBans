# Installation

> [!TIP]
> Download the files from [Releases](https://github.com/PumboMC/PumboBans/releases/latest), or [build from source](#building).

**On PumboProx**

1. Put `PumboBans-v<version>-for-PumboProx.wasm` into the proxy's `plugins/` folder.
2. Start the proxy. The first start creates `plugins/pumbo-bans/config.yml` with comments.
3. Recommended in `pumboprox.yml`, so nobody joins while PumboBans is not running:

   ```yaml
   plugins:
     required-plugins: [pumbo-bans]
   ```

4. Give your staff `pumbo.bans.*` in the proxy's `permissions.yml`.

**On Pumpkin**

1. Put the file that matches your Pumpkin version into the server's `plugins/` folder.
2. **Pumpkin's plugin sandbox.** PumboBans needs `fs.read.data` and `fs.write.data`: it reads and writes only its own data folder and has no network access. Pumpkin asks about them in the console on the first start. On a hosting panel the server runs without a terminal, so Pumpkin cannot ask: it refuses them and the plugin does not load. Approve them in `pumpkin.toml`:

   ```toml
   [plugins.overrides.pumbobans]
   allowed_permissions = ["fs.read.data", "fs.write.data"]
   ```

   This also overrides a refusal kept in `plugins/permission_cache.json`. Write the names with dots.
3. Start the server. The first start creates `plugins/data/pumbobans/config.yml` and the language files.
4. Operators get the moderation commands by default. To take over the server's existing bans, run `/pumbobans import vanilla`.

## Two builds

The punishment rules live in one shared core. You pick the build that fits your setup.

| Build | File | Where it goes | What is different |
| --- | --- | --- | --- |
| 🌐 **PumboProx** (whole network) | `PumboBans-v<version>-for-PumboProx.wasm` | `plugins/` of the proxy | One database for every server. Banned players are refused at the proxy, and a ban disconnects a player from any server. |
| 🎃 **Pumpkin 0.3.0** (one server, Minecraft 26.4) | `PumboBans-v<version>-for-Pumpkin-0.3.0.wasm` | `plugins/` of the server | Bans, mutes and history for that server. `/ban`, `/kick` and `/banlist` replace the server's own commands. |

## Pumpkin versions

Each Pumpkin release loads only its own file:

- Pumpkin 0.3.0+26.4-26.70: `PumboBans-v<version>-for-Pumpkin-0.3.0.wasm`, or the file on the Pumpkin market

The files are in the [latest release](https://github.com/PumboMC/PumboBans/releases/latest). Files for Pumpkin 0.2.2, 0.2.1, 0.2.0 and 0.1.0-dev are in PumboBans 0.1.4-beta and earlier.

## Building

You need [rustup](https://rustup.rs). The Rust version and the WebAssembly targets are pinned in `rust-toolchain.toml`, and rustup installs them on the first build.

Cargo fetches the shared Pumbo libraries (`pumbo-common`, `pumbo-sdk`) from the [PumboProx](https://github.com/PumboMC/PumboProx) repository on the first build.

Pumpkin build (`PumboBans-26.4.wasm` in `plugins/pumbo-bans-pumpkin/dist/`, for Pumpkin 0.3.0):

```sh
plugins/pumbo-bans-pumpkin/build.sh
```

PumboProx build (`plugins/pumbo-bans-prox/dist/pumbo-bans.wasm`):

```sh
plugins/pumbo-bans-prox/build.sh
```

Tests of the core and both builds:

```sh
cargo test
```
