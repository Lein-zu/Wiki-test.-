# Phase C · Material adoption and workspace migration

Scope: Phase C only, as specified in [the master brief](../../NEUMORPHIC_REDESIGN_SPEC.md). Started from Phase B handoff `01c36ee80d0324dc0b06ec98bb720ad84d7db1eb` on `design/windows-native-mica`. Existing Phase A research and Phase B component contracts remain authoritative. No new material package, window backend, document schema, storage engine, geometry algorithm or dependency was needed.

## Production architecture

- `rust-app/index.html` loads generated `src/material/tokens.css`, workbench geometry in `style.css`, then shared `src/material/controls.css`. There is one role source: [Phase A token registry](phase-a/tokens.json). The generator's output supplies a light root fallback as well as scoped light, dark and System themes. Runtime title selection uses `--lf-light-title`; theme resolution, material ownership and width preferences remain in `Appearance`.
- `App` owns `lf-material-host`, the effective panel fit and existing focus, popup and guard logic. Explicit adapters on the original native button, input, select and textarea are intentional where replacing the element would complicate owner-specific form submission, refs, keyboard behavior or data geometry. Their recipes come from the same control stylesheet as Phase B's Rust primitives. There is no wrapping button or second click listener.
- Use typed `Action` for Wiki mode and save actions, vector mode tools, Atlas and chronology reload; `Choice` for panel settings, `SelectField` for appearance. Adopt these APIs for new controls where they cover the required semantics; adapt complex existing fields in place. Use flat rows, shared wells, a paper plane and instrument groups rather than relief for every repeating item. Native checkboxes, color pickers and ranges keep native interaction. Timeline event glyphs retain their data-driven layout and authored colors.
- Remove duplicate theme blocks, ancestor-based generic relief and color interpolation from the production stylesheet. Existing pre-Phase-C motion and optional optical feature are not expanded; native Windows frame and the existing read-back-gated Mica implementation are unchanged. The title row is in-app chrome, not a simulated title bar.

## Module adoption

| Owner | Phase C changes | Preserved behavior |
|---|---|---|
| Wiki | Paper editor and preview; distinct active article, bulk selection and mode; compact commands, tab indicators, manuscript typography and independent metadata summary. | Editor draft owner, links/backlinks, previews, protection and history, tab switching, revisions and metadata callbacks. |
| Atlas | Compact map tool row; engraved scale and measurement instrument; independently retractable eras/settings and layers share one row when collapsed; selection uses explicit pressed state. | Tile/rendering path, map and era state, search, geometry and history, validity, measurement, sketch and recovery. |
| Vector | Shared tactile drawing mode group, compact filters and independently retractable layers and object properties; native quick palette fallback; scrollable dock. | Map session, keyboard tools, selection, nodes, canvas bounds, pointer capture, precision, transaction/preview, undo/redo and recovery. |
| Timeline | Bounded chart/table scroll, ruler markings, distinct data-driven and uncertain markers, independently retractable tracks and records. | Exact tick strings, chronology window, filters, category, causal and cross-module relationships, save/undo. |
| Calendars | Paper/recessed native form fields and selectors; independent conversion disclosure preserves raw inputs. | Existing calendar editor, parsing, conversion and result inspection; no new calendar defaults. |
| Workspace / settings | Folder identity, compact solid Workspace and Appearance flyouts, grouped panel choices, keyboard-readable status path. | Existing native commands, sample reset confirmation, preference order, title choices, layout size limits and native material gating. |
| Onboarding | Compact tutorial surface and no separate permanent decorative toolbar; original skip, restart and sample actions. | Existing stored tutorial state, workspace switching, reset and return. |

The pre-existing sidebar, rail, inspector, title tools, context, date, tutorial, status, and vector drawing visibility owners are retained; Focus remains temporary and does not write the visibility preferences. The OS remains the sole owner of native caption, drag and hit testing. The workspace directory stays in the footer and wraps on keyboard focus. A measured proofreading-width manuscript in Focus is deliberate, not a permanent side panel.

## Section persistence extension

`panels.rs::Sections` owns `loreforge.sections.v1`. Known keys, literal 0/1 values only, pipe separated. The defaults preserve the baseline closed/visible sections: wiki-properties=0, atlas-settings=0, atlas-layers=0, vector-layers=0, vector-properties=1, timeline-tracks=0, timeline-records=1, calendar=0. Unknown or invalid entries are ignored. No draft, article ID or workspace path enters the record. Both original v1 pipe records remain byte-compatible; the new record is independent and old builds simply ignore it. A denied storage operation leaves in-session signals usable.

Details children remain mounted while closed. The summary's native mouse and keyboard activation controls the open attribute synchronously. The first integrated run caught three asynchronous callback errors from listening to native `toggle` events on conditional DOM owners. The correction avoids a queued event invoking a disposed WASM closure. No change to business commands or debounce/renderer behavior is involved.

## Verification

See [visual regression record](VISUAL_REGRESSION.md), [performance samples](PERF_METRICS.md) and [accessibility record](ACCESSIBILITY_AUDIT.md). CI runs `cargo fmt --all -- --check`, strict WASM Clippy, locked release build, independently built Phase B gallery, source parity checks, and all three release-browser suites. The browser suites exercise the real release Leptos UI with isolated test data and local synthetic IPC; the vector suite additionally exercises the existing Rust core bridge. The independent HTML fixture is a CSS geometry comparison only. Installed Windows/WebView2 appearance, real Mica pixels, native screenshots, DPI and long-duration device resource usage remain unverified here.

## Phase boundary

Phase D may refine the already gated native material and optical/motion paths only after reading this report and the Phase A/B contracts. Do not start by recreating the palette, layout signals or components. Keep new effects on short-lived, explicitly allowed overlays; retain meaningful opaque fallback, input semantics and authored artwork. Native performance and assistive technology acceptance are separate from this browser verification. No merge to main or release is part of Phase C.

The follow-up run at `20b8f10` passed chronology and vector including the previously failing callback check, but the newly added footer-path assertion exposed that programmatic focus did not match the browser's focus-visible heuristic. Commit `0e0f100` makes the full path readable on focus while retaining a focus-visible outline. The final candidate is being rebuilt and exercised by [CI 50866120943](https://github.com/Lein-zu/Wiki-test.-/actions/runs/50866120943); see the CI record for its eventual result.
