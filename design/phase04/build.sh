#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/../.."
for f in tokens materials components animations; do cmp "design/prototype/$f.css" "rust-app/materials/$f.css"; done
cmp design/prototype/modules/modules.css rust-app/materials/modules.css
for f in mark paper-grain basin-map; do cmp "design/prototype/assets/$f.svg" "rust-app/assets/$f.svg"; done
cd rust-app
cargo build --locked --release --target wasm32-unknown-unknown -p loreforge-ui
mkdir -p dist
wasm-bindgen --target web --out-dir dist target/wasm32-unknown-unknown/release/loreforge-ui.wasm
cp -R assets dist/
cp materials/*.css style.css dist/
python3 - <<'PY'
from pathlib import Path
p=Path('index.html').read_text().replace('<link data-trunk rel="copy-dir" href="assets">','').replace('data-trunk ','').replace('href="materials/','href="').replace('rel="css"','rel="stylesheet"').replace('<link rel="rust">','').replace('<body></body>','<body><script type="module">import init from "./loreforge-ui.js";await init();</script></body>')
Path('dist/index.html').write_text(p)
PY
