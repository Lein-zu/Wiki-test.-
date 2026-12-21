# Workstation feasibility · 21 December 2026

Base 39b844e on design/windows-native-mica. Keep the experiment isolated. Scope is the Leptos shell and its styles, plus the small, local optical layer. No geometry, storage, window permission or document migration is needed.

The previous release screenshots (run 50710500249, synthetic IPC) show an Atlas viewport beginning near y=330 at 1280×920 and the Vector board near y=385 at 1120×760. The rail wraps Timeline. A single toolbar flag leaves tutorials, historical controls and editing chrome behind. Vector has a second inspector toggle that writes transient state. The CSS also has a translucent palette shade and residual rail shadow in performance mode.

Keep the existing light lavender and AA foreground roles. Group secondary tools by task, keep risk and save controls, allow independent rail, helper and module visibility, and collapse transiently while working. Preserve mounted inputs, hidden-state semantics and the title restore path. Fit the stage to available height. Use short composited feedback, never animate canvas geometry.

Rechecked the six pinned design trees in DESIGN_SOURCE_AUDIT.md and gentpan/liquidglass at d5db099ef00828496aa2733e4f35542c05a0b1f8. Its MIT createGlass controller owns a ResizeObserver, generated SVG and PNG data URLs. The production CSP allows blob images only in addition to self. Prefer an opt-in bounded local displacement map derived from renderLensMap, using blob URLs and cleanup. Keep controls outside the filter. Retain the six-surface browser lab. Avoid the custom elements' ownership of children, injected CSS and springs, and the video renderer's frame loop. Unsupported and accessibility modes stay solid.

Windows composition already uses Tauri Effect::Mica, a transparent Windows host, preference and DWM readback. Retain these gates. Native appearance and costs require a real Windows 11 desktop. Measure release WebAssembly and a separate CSS fixture in CI with synthetic data. Report renderer figures separately from whole-application results.
