#!/usr/bin/env bash
# Builds the Leptos WASM frontend into a folder the server can serve:
#   scripts/build-web.sh [out-dir] [--release]
# Works both inside `nix develop` and offline inside `nix build .#docker`.
set -euo pipefail
root=$(cd "$(dirname "$0")/.." && pwd)
out=${1:-$root/target/web}
profile=dev
dir=debug
if [ "${2:-}" = "--release" ]; then
  profile=release
  dir=release
fi

cd "$root"
cargo build ${CARGO_OFFLINE:+--offline} --profile "$profile" --target wasm32-unknown-unknown -p imperial-web
mkdir -p "$out"
wasm-bindgen --target web --no-typescript --out-name imperial_web --out-dir "$out" "target/wasm32-unknown-unknown/$dir/imperial-web.wasm"
cp crates/web/index.html crates/web/style.css crates/web/manifest.json packaging/imperial.svg "$out/"
echo "Imperial web app built in $out"
