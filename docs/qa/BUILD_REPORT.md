# Phase 07 · Experimental Windows 11 x64 build

27 December 2026 · **Experimental installer built, smoke-tested and published; HOLD general release pending laptop acceptance.**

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

## Initial build state (historical)

At report preparation the initial job had passed runner setup, checkout and candidate/toolchain checks and was installing pinned release tools. No installer filename, bytes, hash, smoke outcome or artifact is claimed before the runner completes. The verified final result is recorded below.

## Faster reproducible packaging route

Historical desktop job 160346205649 spent 8m55s compiling Trunk and 9m53s compiling Tauri CLI before packaging. To reduce waiting time, a second attempt uses the same official pinned CLI versions from their upstream Windows x64 archives: Trunk v0.21.14 with the published matching SHA-256 sidecar, Tauri CLI v2.13.1 with pinned archive SHA-256 `b4ecddd30c3150e0c9ca829a2b65d8c56e03adfb94bb9bb2437cafb2c0b32f3c`. Both actual hashes and reported versions are required in the candidate manifest. The application still builds from the committed lockfile. The first run is independent, not selected for delivery while the faster packaging route is being evaluated. No cancellation capability was provided by the repository connector.

Second build source [eac5bb950c4868c8ed27a3c0402105926b98313b](https://github.com/Lein-zu/Wiki-test.-/commit/eac5bb950c4868c8ed27a3c0402105926b98313b) · [run 52172869167](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52172869167). Recursive source-manifest comparison against 5c6deed confirmed all 158 production Rust-app and shared kit blobs are identical (excluding test-only paths). Documentation-only updates on the branch do not change that source revision.

## Build attempt 52172869167 — package built, publication blocked

- [Windows job 161331859348](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52172869167/job/161331859348) on Windows Server 2022 completed the locked release frontend/host compilation, NSIS bundling and manifest validation. Trunk archive SHA-256 `cd6ac15b9daff0365e5695036791ef2ce3c63f61c014f5a8c532363266e4569c`; Tauri archive SHA-256 as pinned above. The packaging output was Loreforge_0.2.0_x64-setup.exe, 5,698,318 bytes, SHA-256 `79b71718697a111d9cce8900ceb7a6fa96f72c9e3a008872d3ba6aa3aaca6066`. **Withheld, not approved for download.**
- LF07-001: first installation returned success and an executable existed, but its hash was not equal to the expected compiled-executable hash. No actual installed hash or size was logged in that first harness. No launch, save, shutdown or uninstallation test was reached. No claim of corrupted package or data is made without the missing diagnostics. Evidence [17999979761](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52172869167/artifacts/17999979761) includes build manifest and failed smoke JSON. The publication step was correctly skipped.
- Retry [86fd33ac67ca6c9229d6d96a0e7e26686f9ff992](https://github.com/Lein-zu/Wiki-test.-/commit/86fd33ac67ca6c9229d6d96a0e7e26686f9ff992), [run 52173767831](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52173767831) adds verification of the generated NSIS recipe path, extracted x64 executable, its size and SHA-256 compared with the compiled executable, then requires the installed bytes to converge to exactly that hash within 30 seconds. Each distinct installed observation is logged. This corrects a possible harness race without relaxing any integrity criterion. Whether that is the cause remains unconfirmed until the retry. Both upstream archive hashes are now pinned. No application inputs changed.

## Root cause of LF07-001 and exact correction

[Run 52173767831 job 161334767656](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52173767831/job/161334767656) reproduced the raw hash mismatch **before installation**. 7-Zip extracted a valid x64 PE payload of exactly 18,969,600 bytes, matching the recipe's source length, but differing in SHA-256. The job log explicitly says "Patching ... with bundle type information: nsis". [Upstream Tauri 2.13.1 bundler](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle.rs#L42-L101) replaces the first `__TAURI_BUNDLE_TYPE_VAR_UNK` marker with `__TAURI_BUNDLE_TYPE_VAR_NSS` for NSIS. [The same bundler](https://github.com/tauri-apps/tauri/blob/tauri-cli-v2.13.1/crates/tauri-bundler/src/bundle.rs#L135-L224) snapshots the original and restores it after each bundle. This explains why comparing the installed/extracted payload directly against the post-bundling unpatched executable was an invalid integrity criterion. It is a harness defect, not observed data corruption.

- The archived [payload comparison](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52173767831/artifacts/18001157584) is preserved in `build-data/52173767831/payload-integrity.json`. The earlier failed attempt's raw files are in `build-data/52172869167/`. No install or startup test ran in 52173767831.
- Corrected contract: [payload_contract.py](../../tools/phase07/payload_contract.py) models exactly the documented first-marker patch, demands full byte equality to that expectation and rejects any other byte difference. Local positive and four negative controls passed; the original byte-equality guard remains for the installed file versus extracted package payload. No application fix, code signing change, security bypass or executable alteration is made.
- Candidate [c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e](https://github.com/Lein-zu/Wiki-test.-/commit/c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e), [run 52174783155](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155) executes corrected validation before any smoke or publication. Keep LF07-001 open until this exact end-to-end check passes.

## Final decision — verified experimental installer

**Phase 07 packaging and hosted smoke PASS.** [Run 52174783155, attempt 1](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155/job/161338081837) completed every gate on Windows Server 2022 x64 (10.0.20348, runner image win22 20261213.394.1). Rust 1.100.1, Cargo 1.100.1, Trunk 0.21.14, Tauri CLI 2.13.1. The application source remains the tested Phase 06E implementation; packaging source is `c503d19dd2c57ff32c77e0882c8f66eb8ff55b4e`. No merge into main.

| Final build item | Verified value |
|---|---|
| Installer download | [Loreforge experimental Windows x64 artifact ZIP](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155/artifacts/18001099513) (GitHub sign-in may be required, expires 26 January 2027) |
| Filename | Loreforge_0.2.0_x64-setup.exe |
| Installer bytes | 5,697,076 (5.43 MiB / 5.70 MB) |
| Installer SHA-256 | `24fac6371d92099f2b38ca07f6cd7afd1bf1b1f722d7a3d007becb76bc56f74c` |
| ZIP SHA-256 | `add3d3edcfe001aa844c2111472c07787b75c877391398aedfb534cacd487164` |
| Cargo.lock SHA-256 | `97153979c093b355641b96debc8dc93e3ccbd54e838b8ece21a5a5d909ad71b6` |
| Installed executable | 18,969,600 bytes; `72e29755296d2e49221ae28fa7bf9e069ee5250fd36b2b3892d19202e1e88814` |
| Raw smoke/screenshots | [Evidence artifact 18002466789](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52174783155/artifacts/18002466789) |

Downloaded both published ZIPs independently. Their SHA-256 values match GitHub's artifact digests. Extracted the setup executable, checked all 5,697,076 bytes and SHA-256 against SHA256SUMS.txt and both copies of build-manifest.json. The manifest and raw retained test records are in [build-data/52174783155](build-data/52174783155/). The separately published evidence contains screenshots of both installed launches.

LF07-001 **verified resolved as a test-harness defect**: 7-Zip extracted the same length as the release binary. Upstream marker offset 15,261,682 accounted for the entire patch; the expected patched hash and actual extracted hash matched. Every other byte was identical. Both installed executables had exactly the extracted payload hash. All four negative contract controls passed. The redundant original source-build run 52172340171 independently built but failed the old raw-hash smoke assertion; it published no installer. Neither earlier failed setup is selected.

| Test | Verified actual |
|---|---|
| 07-INSTALL-1/2 | Pass. Silent current-user NSIS install twice, exact embedded executable SHA-256 both times, preexisting files preserved. |
| 07-START-IPC-1/2 | Pass. Real installed Tauri/WebView2 window, Edge/WebView2 131, six webview children in each traced process tree, opaque fallback, expected local assets. Actual native workspace search, Markdown save and reopened article. Both runs had zero page errors and no external requests during the page-level deny/reload check. |
| 07-SHUTDOWN-1/2 | Pass. Normal WM_CLOSE, exit code zero each time, preserved all three synthetic files. |
| 07-UNINSTALL-1/2 | Pass. Main executable removed both times, all three synthetic authored files verified byte-identical, including pre-existing default and external workspace sentinels and the newly saved Markdown file. Reinstallation reopened the saved article. |

Eight explicit smoke records passed; all CI job steps passed. The 12,828 ms and 1,532 ms harness measurements include CDP attachment, reload and IPC checks, not pure startup performance. Page-level external network denial is not full machine-offline or missing-runtime installation verification. The test did not exercise optional removal of app data or arbitrary older-version upgrades. Both native sessions used opaque fallback, so physical Windows 11 Mica remains unverified. The unsigned NSIS artifact requires no Microsoft Store; installing on a PC without WebView2 may need a connection. No user workspace was used.

**Stop point:** the packaged artifact is permitted only for the user's isolated manual checklist. General release remains HOLD. Do not promote or merge until explicit laptop acceptance.

## Manual acceptance replacement — 27 December 2026

Application commit `dfaf1e6e2d6c1eced231fb7da4fd97fce24f2601` on `design/prototype-sage`. LFMA-001–003 arose from the user's installed-app testing. See [targeted remediation and evidence](MANUAL_ACCEPTANCE_FIXES.md). Runs 52196267363 and 52197019126 compiled packages but failed their installed interaction smoke and correctly withheld publication (first assumed-center click; second native confirmation did not complete). No failed-package installer was released. The in-app confirmation and true same-frame preview hit-target tests passed in the full browser job 52198509352. All four targeted deletion core checks passed again on the Windows builder. [Replacement build 52198509348](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348) is producing the unmerged candidate; publication requires clean installed smoke and checksum verification. Do not present an installer filename/hash for it until artifact publication and independent download validation finish.

**Replacement verified and published.** Build 52198509348 attempt 1, job 161414596581; exact source `dfaf1e6e2d6c1eced231fb7da4fd97fce24f2601`. Windows Server 2022 build 20348, AMD64 runner image win22 20261213.394.1; Rust/Cargo 1.100.1, Trunk 0.21.14, Tauri CLI 2.13.1, locked dependencies. Per-user unsigned NSIS package, target x86_64-pc-windows-msvc; existing WebView2 prerequisite/bootstrapper behavior unchanged. [Installer ZIP artifact 18011027870](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348/artifacts/18011027870) contains `Loreforge_0.2.0_x64-setup.exe` (5,697,157 bytes) plus SHA256SUMS.txt and manifest. Downloaded independently; exact SHA-256 `dc10f49860cdbc4e974c57fcec6e111553e8c1c2cce19fd8d5bbd6870b30534d` matches. The installed payload on both cycles matched the separately extracted payload (SHA-256 `887a33d3e86f573df57edaf538816b832b6b01a784f08ed3204ccfd1ea9ae0e2`). [Smoke artifact 18011107717](https://github.com/Lein-zu/Wiki-test.-/actions/runs/52198509348/artifacts/18011107717) reports nine passing cases including LFMA-001–003 on installed WebView2; no external requests or uncaught page errors, two clean shutdown/uninstall cycles, three authored files preserved. [Raw evidence](evidence/manual-acceptance/). Native runner opaque fallback; actual laptop Mica, scaling and all manual acceptance conditions remain pending. No main merge.
