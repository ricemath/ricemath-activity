#!/usr/bin/env bash
# Builds the npm package files of wasm/js/: the WebAssembly module and the licence files.
# The copies are git-ignored; nothing is published here. Usage: wasm/build-npm.sh
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/.." && pwd)"
# cargo from PATH, else the default rustup location.
cargo="$(command -v cargo || echo "${CARGO_HOME:-$HOME/.cargo}/bin/cargo")"
"$cargo" build --release --locked --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
cp "$root/target/wasm32-unknown-unknown/release/ricemath_activity_wasm.wasm" "$root/wasm/js/activity.wasm"
for file in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$file" "$root/wasm/js/$file"
  cmp "$root/$file" "$root/wasm/js/$file"
done
echo "build-npm: wasm/js/activity.wasm LICENSE-MIT LICENSE-APACHE NOTICE"
