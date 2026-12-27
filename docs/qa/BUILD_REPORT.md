# Phase 07 · Experimental Windows 11 x64 build

27 December 2026 · **HOLD general release; candidate packaging validation in progress.**

## Source and prerequisites

| Item | Evidence |
|---|---|
| Branch | `design/prototype-sage` only |
| Application revision | `5c6deedcab3b98f9d6e547a9c6526623c9dc4d69` |
| Phase 06E report commit | `7fb0702d12560c5f760dad355b6ad9a5c56a92d8` |
| Exact initial packaging source | [4048f0f7e6b8a2bcad6e9aae222faf152e74bffd](https://github.com/Lein-zu/Wiki-test.-/commit/4048f0f7e6b8a2bcad6e9aae222faf152e74bffd) |
| Initial workflow | [52172340171](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52172340171), Windows job 161330143173 |
| Package intent | Loreforge 0.2.0, `com.loreforge.desktop`, release NSIS, x86_64 MSVC, per-user, unsigned |
| Main unchanged | `5a13330665326bba99057a63a44dd1f935af6aee` at start of Phase 07 |

Readiness is restricted to a separately authorized experimental test installer. The unresolved impact and verification gates in [RELEASE_READINESS](RELEASE_READINESS.md), [REMEDIATION_REPORT](REMEDIATION_REPORT.md) and [BUG_LOG](BUG_LOG.md) are binding. LF06-040 was resolved on the experimental branch; no confirmed critical defect remains known open. No general release decision is made.

The 06E Linux and Windows desktop jobs in 52094364897 completed with 114 and 107 executed passing test invocations respectively, zero failures and nine ignored on each. Format, lint, WASM and native IPC passed. Chronology workloads and RustSec passed, with maintenance warnings retained. All five jobs in 52094364922 passed and six real hosted Windows launches and clean closes used opaque fallback. Presentation 52095052467 passed 33 matched geometry states, three negative controls, bounded functional smokes and bitmap cleanup. Native vector run 52094833466 passed both 30k/300k/12 release workloads. Application inputs are unchanged between that revision and the packaging source. Read build documentation in [rust-app README](../../rust-app/README.md) and configuration in [tauri.conf.json](../../rust-app/src-tauri/tauri.conf.json).

## Build and publication procedure

The local working environment is Linux and cannot produce/verify a native Windows installer. The dedicated [workflow](../../.github/workflows/phase07-windows.yml) uses GitHub-hosted Windows Server 2022 x64, checkout at the full source SHA, Rust 1.100.1 and the wasm32-unknown-unknown target, Trunk 0.21.14 and tauri-cli 2.13.1 installed with `--locked`. Uses the committed Cargo.lock and build command `trunk build --release --locked`. No dependency updates are requested. The workflow rejects a different branch, missing inputs, different Rust compiler architecture, changed tracked configuration/lockfile, missing assets, unexpected package metadata or non-x64 payload. Packaging uses:

```powershell
cd rust-app
$env:RUSTUP_TOOLCHAIN = '1.100.1'
cargo tauri build --bundles nsis --config '{"bundle":{"windows":{"webviewInstallMode":{"type":"downloadBootstrapper","silent":true},"nsis":{"installMode":"currentUser"}}}}' -- --locked
```

The candidate keeps the product identifier, package version, application CSP, Mica implementation, local material fallbacks and production assets. The overlay sets the installer scope and Evergreen download bootstrapper explicitly. There is no Store or installer signing dependency. Missing WebView2 can require network during installation; the application itself is offline-first. Not a bit-for-bit build claim (hosted runner, toolchain, downloaded runtime/bootstrapper and packaging metadata can vary).

The [manifest verifier](../../tools/phase07/package.py) checks all local asset bytes, required license, WASM/JS, x64 PE payload, version/architecture in setup filename, locked configuration and installer SHA-256. It stages the installer, SHA256SUMS.txt and build-manifest.json. [Windows smoke](../../tools/phase07/windows_smoke.py) only runs on disposable hosted workers. It seeds a synthetic app-managed and external workspace, installs silently, attaches to a loopback-only disposable WebView2 profile, checks the production UI, blocks external web requests during reload and real native IPC, saves/reopens a Markdown article, closes via WM_CLOSE, uninstalls, repeats installation and verifies retained bytes. It refuses preexisting app-data directories. Failure prevents upload of the release artifact; evidence uploads separately. It does not prove full OS-offline startup, uninstallation of arbitrary previous releases, native Windows 11 Mica or actual user's document integrity.

## Current build state

At report preparation the initial job had passed runner setup, checkout and candidate/toolchain checks and was installing pinned release tools. No installer filename, bytes, hash, smoke outcome or artifact is claimed before the runner completes. The final result and any retry will be appended after verification.

## Faster reproducible packaging route

Historical desktop job 160346205649 spent 8m55s compiling Trunk and 9m53s compiling Tauri CLI before packaging. To reduce waiting time, a second attempt uses the same official pinned CLI versions from their upstream Windows x64 archives: Trunk v0.21.14 with the published matching SHA-256 sidecar, Tauri CLI v2.13.1 with pinned archive SHA-256 `b4ecddd30c3150e0c9ca829a2b65d8c56e03adfb94bb9bb2437cafb2c0b32f3c`. Both actual hashes and reported versions are required in the candidate manifest. The application still builds from the committed lockfile. The first run is independent, not selected for delivery while the faster packaging route is being evaluated. No cancellation capability was provided by the repository connector.

Second build source [eac5bb950c4868c8ed27a3c0402105926b98313b](https://github.com/Lein-zu/Wiki-test.-/commit/eac5bb950c4868c8ed27a3c0402105926b98313b) · [run 52172869167](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52172869167). Recursive source-manifest comparison against 5c6deed confirmed all 158 production Rust-app and shared kit blobs are identical (excluding test-only paths). Documentation-only updates on the branch do not change that source revision.
