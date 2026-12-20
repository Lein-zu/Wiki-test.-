# Loreforge Phase 1 visual studies

Original static documentation artboards, not application code. All screens 1366×768; open SVGs individually at 100% zoom. Synthetic sample world data only (inspired by the existing fictional Sere Basin fixture; no personal lore). Flat colors simulate the *appearance* of the proposed material system, not real Mica.

## Recommended: Meridian

![Meridian Wiki](meridian-wiki.svg)

[Atlas](meridian-atlas.svg) · [Vector](meridian-vector.svg) · [Chronology](meridian-chronology.svg)

## Alternatives

![Scriptorium Wiki](scriptorium-wiki.svg)

[Atlas](scriptorium-atlas.svg) · [Vector](scriptorium-vector.svg) · [Chronology](scriptorium-chronology.svg)

![Contour Wiki](contour-wiki.svg)

[Atlas](contour-atlas.svg) · [Vector](contour-vector.svg) · [Chronology](contour-chronology.svg)

## Identity

![Identity sheet](identity-sheet.svg)

[Meridian mark](logo-meridian.svg) · [Scriptorium mark](logo-scriptorium.svg) · [Contour mark](logo-contour.svg)

## Interactive study

Open [interaction-study.html](interaction-study.html) in a local browser. GitHub displays HTML source rather than executing it. No network, application services, IPC, persisted user content, production app changes or external dependencies. Controls for New, overflow, command palette and hierarchy are local interaction demonstrations; actual data commands deliberately report illustrative status only. Unimplemented module rail actions in this standalone mock are disabled, not proposed disabled production navigation. 

## Verification boundary

- Static checks performed locally: PowerShell XML parse succeeded for 12 individual 1366×768 screens, three 32×32 logo SVGs and 1200×480 identity sheet; dimensions confirmed. Node `--check` on extracted interaction JavaScript returned exit 0. Contrast ratios computed and placeholder colors adjusted in VISUAL_IDENTITY. 
- Headless screenshot attempt returned exit 1 with no file; browser sandbox explicitly blocked local file URL. No visual inspection of rendered pixels or real interactive keyboard test completed. These are renderable SVG source artboards, not captured screenshots; inspect their rendered results before accepting detail-level spacing. Native desktop measurements, logo raster small-size check, full-screen and 1920/2560/scale validation remain outstanding.
- No production files, dependencies, icons, or legacy prototype modified. Phase 2 must establish original native baseline before altering product UI. See [Design research](../DESIGN_RESEARCH.md), [directions](../DESIGN_DIRECTIONS.md), [visual identity](../VISUAL_IDENTITY.md), [interaction spec](../INTERACTION_SPEC.md), and [source compliance](../../../DESIGN_SOURCE_AUDIT.md).
