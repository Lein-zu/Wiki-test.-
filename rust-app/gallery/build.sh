#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
node gallery/generate-tokens.mjs --check
cargo build --locked --release --target wasm32-unknown-unknown --example material_gallery
output=target/material-gallery
mkdir -p "$output"
wasm-bindgen --target web --out-dir "$output" target/wasm32-unknown-unknown/release/examples/material_gallery.wasm
cp gallery/{index.html,gallery.css} src/material/{tokens.css,controls.css} "$output/"
