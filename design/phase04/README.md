# Phase 04 migration

Source: [master guide v2.0](https://docs.google.com/document/d/10nQac7ql4smlaP_EVzp34Ugh9ftJij84ec6vNV-xsmg/edit), owner-approved `design/prototype-sage`, prototype tree d8950a152e55888a2d35398db0cc4c11560145f6 and Phase 03 at b77d8b49ddb4f44a440a4818d95694ca912648b9.

Production consumes the original Phase 03 kit and the five byte-identical approved CSS files. Trunk stages these and the three original SVG assets. The app uses the actual existing Rust controllers. The approved map SVG is reused only as an onboarding illustration and as an isolated browser-test fixture. It is not installed in user workspaces. The old global dark cascade was removed. The production-only stylesheet adapts renderer geometry, real control forms and layouts not represented by the demonstration. No app-data schema, native permission, Tauri configuration, IPC command, core or store change is intended.

The separate presentation preferences use a versioned local storage key outside the lore files. Widths and collapsed flags are stored by workspace path; concentration and compact reveal are transient. The existing business state stays mounted across route changes; the original dirty and recovery gates remain in the controllers. All fifteen vector tools use the same existing renderer and history handlers.

The almanac uses the established CalendarEngine and exact Moment values, with at most 42 day cells per page. Calendar records, event editing and conversion retain the existing chronology controls. Settings alter actual local presentation, and onboarding opens the existing isolated sample workspace using its native handler.

## Verification

Run `bash design/phase04/build.sh` with the Phase 03 pinned Rust and wasm-bindgen CLI; install Playwright 1.52.0 and Pillow 11.2.1 and Chromium, then `python design/phase04/compare.py`. Browser captures use the existing regression bridges and do not write to user data. The comparison files include raw reference and production captures and differences. The harness translates the approved sample text, raster map, events and calendar into actual service record shapes for the comparison. The vector fixture constructs the approved territorial paths through real native vector plan/apply/save transactions in a disposable workspace; Workspace and Settings use real control contracts with different available data. These are review evidence, not a pixel-parity certificate. See the separately recorded verification and outstanding visual discrepancies. Prototype controls with no equivalent service are not represented as real business actions.

See [verification history](VERIFICATION.md). No Phase 05 work, native material effects, or merge to main.
