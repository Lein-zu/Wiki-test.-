# Phase 03 · Sage component laboratory

[Master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit) · [Approved prototype](../prototype/index.html) · [Baseline audit](../prototype/PHASE_00_AUDIT.md) · [Original acceptance notes](../prototype/VISUAL_ACCEPTANCE.md)

The owner confirmed `design/prototype-sage` for this port. The visual source is the tree at `d8950a152e55888a2d35398db0cc4c11560145f6`. The pending flag in the historical prototype notes predates that confirmation. Only the component laboratory is implemented here. Production still uses its existing interface.

## Run locally

Use the repository's Rust 1.100.1 toolchain, wasm32-unknown-unknown target, wasm-bindgen CLI 0.2.130, Node and Python. The [workflow](../../.github/workflows/phase03.yml) pins the CLI archive digest and test packages. Run these commands from the checkout root.

```sh
bash design/phase03/build.sh
python3 -m http.server 8080 --bind 127.0.0.1 --directory rust-app/target/phase03
```

Visit http://127.0.0.1:8080/ in a desktop browser. Once built the lab only needs its local static files. A loopback server supplies the WASM MIME type. No Tauri process, workspace, credentials, network font or external service is involved. To reproduce the visual and performance evidence, stop the server and run the checks below. Browser installation requires connectivity once.

```sh
node design/prototype/tests/contracts.cjs
python3 -m pip install playwright==1.52.0 pillow==11.2.1
python3 -m playwright install chromium
python3 design/phase03/compare.py
```

The build stages a temporary example in an unused path under rust-app/examples and removes it on exit. It uses the project's locked dependencies without adding a manifest, production route, flag or runtime package. It refuses to replace a pre-existing example. Browser tests use new contexts, temporary loopback ports and the prototype's fictional records. The reference page may write its own demo settings inside its disposable context.

## Ownership

| Layer | Responsibility |
|---|---|
| [Source assets](assets.cjs) | Copy the reference document head and preserve stylesheet order. Extract verbatim SVG path markup and the compass from common.js. Compare the generated Rust source with the checked-in glyph module before building. Only these trusted static fragments use inner HTML. |
| [Kit](lab/kit.rs) | Leptos views with native controls and named content slots. No workspace state, disk access, persistence, Tauri commands, calendar math, geometry or Git calls. |
| [Laboratory](lab/main.rs) | Mount the actual Leptos shell and populate its navigation, status, preview and overlay slots with sample data. |
| [Specimens](lab/specimens.rs) | Visual examples, sample control state and preview cards. The SVG and control layout remain live DOM throughout the lab. |
| [Browser adapter](host.js) | Single document lifetime. Route demonstration intents, focus, pointer capture, resizing, hold timing and menu positioning. Leptos owns the overlay views. A real application would supply its own controller at this boundary. |

CSS and SVG files are copied from the prototype on each build and compared byte for byte in the test. Preserve the original cascade of tokens, materials, components, animations and module CSS. The right inspector inherits its local sage surface, recessed color and light/shadow pair. The engraved compass retains its original bronze geometry. The twelve labelled swatches display the exact reference values. The lab makes no native compositor or optical rendering claims.

[Component contracts and replacement inventory](CONTRACTS.md) · [Verification and performance](VERIFICATION.md)
