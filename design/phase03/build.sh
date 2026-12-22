#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
out="$PWD/rust-app/target/phase03"
mkdir -p "$out/modules"
cp design/prototype/*.css "$out/"
cp design/phase03/host.js "$out/"
cp design/prototype/modules/modules.css "$out/modules/"
cp -R design/prototype/assets/. "$out/assets/"
node design/phase03/assets.cjs "$out"
cd rust-app
test ! -e examples/phase03
mkdir -p examples
cp -R ../design/phase03/lab examples/phase03
trap 'rm -rf examples/phase03' EXIT
cmp "$out/icons.rs" examples/phase03/icons.rs
cargo build --release --locked --target wasm32-unknown-unknown --example phase03
wasm-bindgen --target web --out-dir "$out" target/wasm32-unknown-unknown/release/examples/phase03.wasm
rm "$out/icons.rs"
