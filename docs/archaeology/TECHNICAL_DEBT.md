# Technical debt

Items are prioritized by likely effect on future product work. Findings combine source and documented audit evidence; do not treat an inferred risk as a reproduced defect.

| Priority | Debt / status | Evidence and practical effect |
|---|---|---|
| High | Single serialized workspace service — **Verified** | `src-tauri/src/commands.rs:15–36` routes all operations through `Arc<Mutex<Desktop>>` and `spawn_blocking`; `Workspaces` owns a broad set of services. Long Atlas operations serialize unrelated article/calendar work. AUDIT lines 68 and 114 explicitly identify mutex wait as uninstrumented and global lock coverage as a limitation. |
| High | Atlas vector large-document latency — **Verified audit record, not freshly reproduced** | `AUDIT.md:3,18–30,52–70`: 30k-road interactive edit 67.90 ms median / 152.33 ms p95, versus 50 ms target; large save ~1,935.68 ms, restart 1,343.13 ms. UI WASM map clone and global scans/checkpoint sync remain. |
| High | UI-to-command contract is stringly coupled — **Verified** | `api.rs` accepts `&str` command; UI modules pass literal command names; Tauri registration is a separate list in `src-tauri/src/main.rs:62–104`; most command errors are `String`. Rename/mismatch can escape static checking. |
| High | UI state/draft responsibilities are concentrated and feature-spanning — **Verified structure; inference impact** | `ui.rs` centralizes Editor signals and article workflow; Atlas and chronology depend on shared UI state, generation and cross-feature requests. Full UI replacement cannot merely replace markup; it must retain draft invalidation, pending-close, autosave/recovery and cross-feature consistency. |
| Medium | Desktop lock and filesystem multi-process assumptions — **Verified documentation** | `README.md:59` says app-data lock coordinates app instances; Unix locks writers per mutation, while external programs can still race between final check and replacement. Avoid concurrent external edits on same checkout. |
| Medium | Git interoperability depends on installed Git and trusted user config — **Verified** | `README.md:43` states local config, filters, credentials, SSH setup and executables are trusted. stderr is suppressed due to secrets; diagnosis requires redaction. |
| Medium | Atlas/chronology cross-feature coupling — **Verified** | Chronology validity and map historical links/deletes consult Atlas/workspace state (`workspace.rs`, chronology storage, Atlas commands). Independent DB or module extraction needs consistency/transaction design. |
| Medium | Native Mica implementations diverge — **Verified branch comparison** | `windows-native-mica` uses `windows-sys` and `mica.rs`; Sage uses `windows` and `materials/native.rs`. Neither is in main; lifecycle / fallback contracts need consolidation if adopted. |
| Medium | Performance claims have environment and measurement boundaries — **Verified in audit** | AUDIT lines 16–18 and 74–80 characterize shared host, synthetic fixture, mocked shell, callback timing not frame presentation, and separate process/renderer memory. Do not combine these into whole-app performance claims. |
| Medium | CI does not cover macOS/native interactive behavior — **Verified** | `.github/workflows/desktop.yml:43–112` builds Linux and Windows, browser smoke on Linux; README:90 and audit 114 list macOS and native application checks as open. |
| Low | Current audit documents can go stale and conflict with subsequent branch activity — **Verified history** | Main snapshot is 2026-12-20; design branches extend through Dec 24. Keep current source/hash as authority and identify evidence revision. |
| Low | Historical build/source patterns may retain artifacts no longer used by the desktop runtime — **See dead-code inventory** | Root `index.html` is preserved legacy reference; not a candidate for deletion without explicit product choice. |

## Release / reconstruction recommendations

1. Preserve core value types and pure algorithms; define a typed IPC facade for the replacement UI before porting commands.
2. Add focused contract tests/static checks linking command names to registration (future work, not part of archaeology).
3. Profile current source in the target branch/hardware for vector open/edit/save, plus lock wait and installed-app process set.
4. Consolidate or reject the two experimental Mica paths only after target Windows tests and lifecycle review.
5. Keep source-of-truth file formats stable; version migrations and backward-compatibility behavior before changing durable representations.
