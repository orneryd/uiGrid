#!/usr/bin/env bash
# Build the browser assets consumed by @ornery/ui-grid-vanilla-wasm.
set -euo pipefail
cd "$(dirname "$0")/.."
out="$PWD/dist/ui-grid-dom"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
export CARGO_PROFILE_RELEASE_OPT_LEVEL=s
export CARGO_PROFILE_RELEASE_LTO=fat
export CARGO_PROFILE_RELEASE_CODEGEN_UNITS=1
export CARGO_PROFILE_RELEASE_PANIC=abort
wasm-pack build crates/ui-grid-dom --release --no-opt --target web --out-dir "$tmp" -- --locked
"${WASM_OPT:-wasm-opt}" --enable-bulk-memory --enable-sign-ext --enable-nontrapping-float-to-int \
  --enable-mutable-globals --enable-reference-types --enable-multivalue --strip-debug --strip-producers -Oz --converge \
  "$tmp/ui_grid_dom_bg.wasm" -o "$tmp/renderer.wasm"
mkdir -p "$out"
cp "$tmp"/{renderer.wasm,ui_grid_dom.js,ui_grid_dom.d.ts} "$out"
cd "$out"
shasum -a 256 renderer.wasm ui_grid_dom.js ui_grid_dom.d.ts
