#!/usr/bin/env bash
# Builds the WebAssembly module and copies it, with the licence files, into wasm/js/ for npm pack.
# Usage: wasm/build-npm.sh   (the copied files are git-ignored; never commit a built .wasm)
set -euo pipefail
root="$(cd "${BASH_SOURCE[0]%/*}/.." && pwd)"
cargo build --release --target wasm32-unknown-unknown --manifest-path "$root/wasm/Cargo.toml"
target_dir="${CARGO_TARGET_DIR:-$root/target}"
cp "$target_dir/wasm32-unknown-unknown/release/ricemath_conv_wasm.wasm" "$root/wasm/js/conv.wasm"
for f in LICENSE-MIT LICENSE-APACHE NOTICE; do
  cp "$root/$f" "$root/wasm/js/$f"
done
echo "build-npm: wasm/js/conv.wasm, LICENSE-MIT, LICENSE-APACHE and NOTICE are ready"
