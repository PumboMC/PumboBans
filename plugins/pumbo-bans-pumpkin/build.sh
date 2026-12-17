#!/usr/bin/env bash
# Builds PumboBans for Pumpkin:
#   dist/PumboBans-26.4.wasm -> Pumpkin 0.3.0+26.4-26.70 (Minecraft 26.4, plugin API 0.2)
# Pumpkin links plugins against WASI 0.3, so the target is wasm32-wasip3.
set -euo pipefail
cd "$(dirname "$0")"
ROOT=$(cd ../.. && pwd)
TARGET=wasm32-wasip3
API=0.3.0+26.4-26.70
mkdir -p dist

cargo build --release --target "$TARGET" -p pumbo-bans-pumpkin --locked --target-dir "$ROOT/target/bans-pumpkin"
cp "$ROOT/target/bans-pumpkin/$TARGET/release/pumbo_bans_pumpkin.wasm" dist/PumboBans-26.4.wasm

# The file names the api it was built against in its panic locations; a file
# with another api would not load on this Pumpkin.
if ! grep -qaF "pumpkin-plugin-api-$API/" dist/PumboBans-26.4.wasm; then
  echo "dist/PumboBans-26.4.wasm is not built against pumpkin-plugin-api $API" >&2
  exit 1
fi
# Pumpkin links WASI 0.3 only: a file that imports a WASI 0.2 interface (a
# dependency built for WASI preview 1 or 2) does not load.
if grep -qaE 'wasi:[a-z-]+/[a-z-]+@0\.2\.' dist/PumboBans-26.4.wasm; then
  echo "dist/PumboBans-26.4.wasm imports WASI 0.2, which Pumpkin 0.3.0 does not provide" >&2
  exit 1
fi
ls -l dist/PumboBans-26.4.wasm
