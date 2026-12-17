# Loreforge desktop engineering audit

December 17, 2026 · Reviewed baseline [92c15bd](https://github.com/Lein-zu/Wiki-test.-/commit/92c15bd5b87da8644ef3f82db67ef1d0703eb579) · Tested source [64fe556](https://github.com/Lein-zu/Wiki-test.-/commit/64fe5564f0e32175231b8b629753486dd53fe9d2)

**Release decision** — Suitable for testing on disposable clones. Hold a stable release until the installer and recovery checks below pass. Keep an independent backup of valuable lore.

The review covered the browser prototype, contributor handoff, documentation, Rust workspace and dependency lock, Tauri configuration and assets, tests, workflow and 17 commits through the baseline. The original scaffold used a disk database. [The previous implementation](https://github.com/Lein-zu/Wiki-test.-/commit/bb65ce999db434f795371b6a89198a281c5a4cba) moved indexing into memory and added the desktop and Git services. This pass preserved the prototype, existing paths and file formats. All runtime tests used synthetic content. No private lore checkout was needed.

The findings and verification below describe the audited baseline. The atlas adds persistent geographical drafts, tiled raster assets and atlas tree validation. Its implementation, workflow and verification are recorded in the [atlas guide](ATLAS.md).

## Findings and corrections

| Risk at baseline | Correction | Evidence |
| --- | --- | --- |
| High · A partially staged article could lose its only indexed version during an automatic `git add -A`. | Refuse existing staged changes. Register new paths with intent to add and scope the commit to top-level article paths. Refuse a missing tracked article directory. | Reproduced the old behavior in a scratch Git repository. Tests compare HEAD, index and worktree independently, including a worktree reverted to HEAD. |
| High · Another Git client could replace `FETCH_HEAD` between fetch and merge. | Resolve one exact advertised branch, fetch its object ID with [`--no-write-fetch-head`](https://git-scm.com/docs/git-fetch), disable pruning, and recheck target, branch tip and tree state. Push uses an explicit source ID and destination without force. | Temporary clones exercise both directions, divergence and preservation of a sentinel `FETCH_HEAD`. |
| High · A fast-forward could install a linked or unreadable article before the index discovered it. Git status could hide local changes. | Inspect the incoming articles directory, modes, names and changed UTF-8 bodies. Reject hidden or unmerged index entries, ignored Markdown, active Git operations and index locks. Retain [`--no-overwrite-ignore`](https://git-scm.com/docs/git-merge). | Tests cover invalid bytes, nonportable names, symlinks on Unix, skip-worktree, assume-unchanged, ignored articles and merge state. |
| High · A queued request could run after a workspace change, even when two folders had identical Markdown. A selected directory could also be replaced on disk. | Check the selection generation inside the desktop mutex, including after the folder picker returns. Retain a directory handle and verify identity. Check directories again before publishing a save. | IPC rejects stale reads, saves, commits and selection changes. Unix tests replace an open directory and redirect a remembered selection. |
| High · File replacement could bypass read-only protection or follow an unexpected link. | Reject read-only replacements, invalid directory identities, linked app state and Windows reparse points on checked paths. Unix article opens use no-follow and nonblocking flags and reject multiple hard links. Unix writers take an advisory directory lock. | Read-only, hard-link, lock contention, symlink and stale-write tests. Windows junction behavior still needs a native fixture. |
| Medium · Failed writes or Git operations could leave plausible stale search results. A bad default article could prevent startup. | Mark the index dirty on save failure and before Git mutations. Build the default list on demand. A failed rebuild blocks index answers while direct reads remain available. Return a warning after a successful write if indexing fails. | Tests cover external edits and deletion, failed rebuild, retry without duplicates, switching out of a broken default workspace and untouched database sidecars. |
| Medium · Local Git errors could echo sensitive values and a prior privacy check could carry forward. | Omit subprocess stderr from UI errors. Limit production transports to SSH and HTTPS, suppress credential prompts and clear the UI confirmation after a sync attempt, commit or workspace refresh. | Error redaction, URL validation, mismatched destinations, IPC push gate and browser smoke check. |
| Medium · A conflicted draft had to be copied manually. Closing the window could silently discard edits. | **Keep as new draft** clears the slug and original version while preserving text. The native close handler asks for confirmation when the editor reports pending work. | Browser test exercised draft recovery and pending-state messages. Native dialog behavior remains unverified. |

## File and index contract

Only regular, UTF-8 `articles/<slug>.md` files supply article bodies. The create-only case expects a missing file. Updating an existing article requires its previous text. A save compares the expected body with disk, writes and syncs a temporary file in the same directory, verifies again and publishes it. A new article uses no-clobber creation. If a save returns an index warning, the Markdown is already saved. Repair the reported file and use **Refresh disk**. After a conflict, save the retained draft under a new slug before reopening the original.

Search and backlinks use an in-memory SQLite connection with temporary storage in memory. The database has no path supplied by the workspace. A keyed document table maps slugs to FTS row IDs and a source index accelerates outgoing-link replacement. Full rebuilds use one transaction, reuse prepared statements and skip HTML generation. Search and backlink results can still age between external edits and refresh. Unsupported filenames can remain on disk outside the article list. Review them in the filesystem.

## Verification

Local checks used Debian 13 x86-64, Rust 1.100.1 and Git 2.56.1. The original eight core tests passed before edits. Reproduction commands are in the [desktop README](README.md).

| Check | Observed result on tested source |
| --- | --- |
| Locked core tests | 12 unit and 10 integration tests passed. Both parser tests also passed with storage disabled (`cargo test --locked -p loreforge-core --no-default-features --lib`). |
| Locked Tauri tests | One mocked IPC test passed with save, conflict, search, backlink, private push and stale selection assertions. |
| Formatting and Clippy | Workspace formatting and native all-target and WASM checks passed with warnings denied. Cargo separately flagged future incompatibility in `proc-macro-error2`. |
| Builds | Native Linux debug binary linked and the release WASM target built. The UI dependency tree excluded SQLite and the native storage implementation. |
| Browser smoke check | A temporary Playwright harness loaded the compiled WASM in headless Chromium with a mocked Tauri bridge. It exercised link navigation, a conflicting save, draft recovery, the one-use privacy checkbox and a workspace switch. |
| Synthetic scale check | A single unoptimized run indexed 2,000 articles totaling 8,480,000 bytes in 1.16 s. Reading 2,000 backlinks took 1.33 ms and 100 sequential saves took 178 ms. Counts matched after a rebuild. These timings describe one machine and workload. |
| GitHub Actions | Ubuntu 22.04 and Windows Server 2022 passed formatting and core tests. Packaging was pending at review time. See the [run for the tested source](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50079581408). The [earlier baseline run](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50067634187) passed both installer jobs. Its artifacts predate these changes. |

### Repeat the recovery checks

Use a disposable workspace and create two pages, `a` linking to `b` and `b` containing `original`. Follow the link and edit the second page. While the draft is open, replace `b.md` externally with `external`. Save should report a conflict. Use **Keep as new draft**, enter `copy`, save and refresh. Verify `copy.md` contains the draft, `b.md` still reads `external` and the backlink from `a` still points to `b`. Repeat with an external deletion.

For the synthetic check, generate `a0.md` through `a1999.md` in a temporary workspace. Each file contains 80 repetitions of `geography [[capital]] and a kingdom rich in stories` followed by two LF characters per repetition. Measure a full refresh and a backlink query for `capital`. Replace the first 100 bodies with `New text [[city]]` through the save service. Verify 1,900 incoming links to `capital`, 100 to `city` and 1,900 keyword hits for `geography`. Rebuild and compare counts.

### Dependencies

Cargo Audit 0.23.0 checked a downloaded RustSec snapshot with 1,659 advisories. The pre-upgrade lock matched [RUSTSEC-2026-0459](https://rustsec.org/advisories/RUSTSEC-2026-0459.html). The reported case requires opening a disk database and a mismatched WAL. The current in-memory design does not use that path. Upgraded `rusqlite` from 0.32.1 to 0.41.1 and bundled `libsqlite3-sys` from 0.30.1 to 0.39.1. The final scan reported zero matching vulnerabilities and two unmaintained dependencies, [paste](https://rustsec.org/advisories/RUSTSEC-2024-0436.html) and [proc-macro-error2](https://rustsec.org/advisories/RUSTSEC-2026-0173.html). Both arrive through the UI dependency graph. Track upstream replacements and retest before changing the pinned toolchain. The advisory archive was downloaded from [RustSec](https://github.com/RustSec/advisory-db) on the review date. The scan covers the lockfile. System Git, WebView runtimes and build tools require separate maintenance.

## Remaining release checks

1. **Install and upgrade** — On clean Windows and Linux machines, install the exact CI artifacts, open a workspace with spaces and non-ASCII characters, save, relaunch and upgrade over an existing test profile. Confirm the picker, close and cancel behavior, offline startup, file permissions, Windows junction rejection, CRLF handling and recovery from a missing folder. Test the final distribution signing process separately.
2. **Real Git transport** — Use a disposable private GitHub repository and two clones. Verify HTTPS helper and SSH agent paths, revoked access, changed remotes, a branch advancing during a push and the absence of credentials in UI diagnostics. Inspect the commits to be pushed. Git transport cannot establish privacy, and local Git configuration, filters, helpers and executables are trusted.
3. **Concurrent writers and recovery** — The final check and rename are separate operations. Another editor or malicious process can race path checks, and Git commands do not share a transaction with external clients. Windows coordination across separate application-data directories remains open. Avoid simultaneous writes to one checkout. Test disk-full, antivirus locks, interrupted writes, power loss and recovery from a backup. File sync alone gives no guarantee of directory-entry durability after power loss. There is no persistent draft journal.
4. **Scale and responsiveness** — The service serializes operations. Git helpers can stall, history still checks up to 100 tree entries with separate subprocesses and pull inspects each changed article blob. Large files, FTS memory use and full preview rendering need workload limits and measurements before accepting untrusted workspaces. Benchmark batch Git reads, cancellation and paginated search on representative hardware.
5. **Legacy prototype** — The v0.1 HTML remains unchanged by instruction. Browser storage quota failures, unsaved navigation and shallow backup validation remain concerns. Back up before restoring. The desktop app does not import or modify browser storage.

## MCP boundary

No server, listener, token store or remote write capability was added. Start a future adapter with read-only article lookup, search and backlinks on one explicitly granted workspace. Bind a session to that grant and check its generation under the same service lock as each operation. The generation counter only detects stale requests within a running process. It provides no authentication.

Keep filesystem paths, arbitrary Git arguments, raw SQL and workspace selection outside the tool surface. Treat article text as untrusted data. Add bounded request sizes, pagination, cancellation, explicit write grants and structured conflict results before enabling writes. Require an expected revision or create-only intent and route writes through the Markdown service. Keep commit and push permissions separate from editing. Use a local confirmation for publication. Test revocation, stale sessions and cross-workspace isolation before connecting a client.
