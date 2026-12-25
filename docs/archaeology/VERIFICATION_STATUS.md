# Verification status

## Audited revisions and coverage

- Repository: `Lein-zu/Wiki-test.-`.
- Main: `5a13330665326bba99057a63a44dd1f935af6aee` (`5a13330`, 2026-12-20), 143 tracked paths in tree at inspection.
- Branch tips: `design/phase-1-exploration` `fc203bb`; `design/meridian-lilac-materials` `48c4f56`; `design/prototype-qa` `5ff26b6`; `design/prototype-v2` `5207b01`; `design/windows-native-mica` `64c5c3e`; `design/prototype-sage` `a0eada7`. All merge-base to main `5a13330`.
- Coverage: main crate manifests and implementation structure; command registration and handlers; UI module layout and command calls; source/test inventories; architecture, format, audit and product docs; branch tips, history subjects, diffs and representative experimental source. See [ledger](INVESTIGATION_LEDGER.md).
- Tests/builds/benchmarks: **not run during this archaeology**. Source and previous reports were read; do not describe this branch’s documents as fresh test evidence.

## Existing evidence in repository

- `.github/workflows/desktop.yml:17–112` defines ignored chronology-scale jobs, Rust/core tests with and without default features, strict Clippy, Tauri mock-runtime tests, Linux/Windows installers and Linux Chromium smoke scripts.
- Test sources include core suites: `atlas.rs`, `chronology.rs`, `integrated_scale.rs`, `links.rs`, `metadata.rs`, `sample.rs`, `vector.rs`, `workspaces.rs`; Tauri tests are embedded in `src-tauri/src/commands.rs`; browser scripts are `tests/atlas_browser_smoke.py`, `chronology_browser_smoke.py`, `vector_browser_smoke.py`.
- `AUDIT.md:103–114` records a successful historic CI run on `d70e376`, 100 core tests, three no-default library tests, five Tauri mock IPC tests and Linux Chromium coverage. That is **not** the audited main hash `5a13330`; do not project this report onto later source without checking workflow/run correspondence.
- `AUDIT.md:74–82` narrows browser evidence: mocked surrounding shell; synthetic data; callback spacing is not native frame presentation; remote sync and all cross-module deletion sequences were not exercised.
- `AUDIT.md:114` records installer hashes but says installers were not run; native interaction, dialogs, installed-app WebView memory, physical interruption and long-duration hardware are unverified.

## Findings status

| Claim | Status |
|---|---|
| Core module separation and Tauri/UI flow | Verified by source, not runtime trace. |
| SQLite is ephemeral, Markdown/structured files are durable truth | Verified by `Connection::open_in_memory`, file APIs and README. |
| Feature presence and command registration | Verified statically; full UX behavior not validated here. |
| Vector performance limits and audit numbers | Verified as a prior report; not rerun. |
| Windows Mica behavior | Experimental branch source and historical reports only; not in main, not verified here. |
| Offline operation | Build/dependency layout and AGENTS policy support it; no network-disabled runtime run in this turn. |
| Portability of core to alternative UI | Inference from module/dependency direction; no alternate UI consumer exists to prove it. |
| Dead code | No confirmed dead product code found; see candidate register. |

## Outstanding investigations

- Run full CI at an exact selected branch tip before adopting it.
- Test installed desktop on supported Windows/Linux and actual target hardware; verify dialog, close guard, workspace switch, recovery, and WebView2/native resource lifecycle.
- Exercise Git sync against local and remote divergence, plus credential/environment boundary cases.
- Reproduce Atlas vector latency and memory figures with current hardware/commit, including lock wait and realistic UI input-to-present metrics.
- Test prototype feature parity against production state/persistence/error handling and accessibility.
- Review security/advisories at current lockfile and package versions; no fresh `cargo audit` was run.
