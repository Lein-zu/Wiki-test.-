# Loreforge component gallery

Phase B hosts the target material system in a separate Leptos example. The production Trunk entry, its stylesheet and all workspace modules continue to use the previous design. Use the gallery to evaluate a control before choosing where to adopt it.

From the repository root:

```sh
cd rust-app
rustup toolchain install 1.100.1 --profile minimal --component rustfmt --component clippy --target wasm32-unknown-unknown
cargo install wasm-bindgen-cli --locked --version 0.2.130
bash gallery/build.sh
python3 -m http.server 1421 --bind 127.0.0.1 --directory target/material-gallery
```

Open http://127.0.0.1:1421. Build dependencies require the ordinary Cargo cache or registry at build time. The loaded gallery works from local files served over loopback, with no remote resources, IPC, workspace files or persisted preferences. No gallery code or stylesheet is referenced by `rust-app/index.html`.

## Exercise the components

Use the keyboard and pointer. Press the action and release outside, activate via Space and Enter, select a view and then focus it, exercise the disabled selected tool, and activate Save twice before completing the operation. Enter valid and invalid raw slugs. Collapse and reopen the inspector during editing. Change native radio and range values using arrows. Close the quick popover and modal with Escape. Compare the same floating panel against the patterned sample in all appearance settings. Toggle System and the operating-system dark theme. Tinted surfaces demonstrate glassmorphism through a bounded alpha layer. No blur, refraction, simulated Mica, dynamic optics or morphing transitions are implemented here.

```sh
node ../docs/design/phase-a/check.mjs
node gallery/generate-tokens.mjs --check
cargo fmt --all -- --check
cargo clippy --locked --target wasm32-unknown-unknown --example material_gallery -- -D warnings
python3 -m pip install playwright
python3 -m playwright install chromium
python3 tests/material_gallery.py
```

The tests load actual compiled example WASM, check behavior and capture states under `target/material-gallery-evidence`. The workflow also builds the unchanged production entry and checks that demo-only CSS and the gallery title do not enter its bundle.

## Adoption boundary

`src/material/mod.rs` is shared Rust presentation code. `src/material/tokens.css` is generated from the Phase A JSON registry, and `src/material/controls.css` contains the explicit component surface selectors. `gallery/gallery.css` and `examples/material_gallery.rs` are only the showcase. Future integration must adopt the token declarations in the existing shell namespace and remove conflicting legacy rules for migrated controls. Do not mount the gallery or nest a second theme in the workbench.

The example supplies all transient and controlled state. Production adapters continue to own guard conditions, route dispatch, validation, history, drafts, navigation, resolved native Mica and persistence. See the component contract for remaining owner responsibilities.
