Writing

# Loreforge — Comprehensive Desktop Interface Redesign

Act as a principal desktop product designer, interaction designer, design systems architect, and senior Rust, Leptos and Tauri engineer responsible for the visual and interactive evolution of Loreforge.

Repository: "Lein-zu/Wiki-test.-"

## 1. Objective

Transform Loreforge into a distinctive, polished, lightweight desktop worldbuilding environment with a coherent material-based visual identity.

The interface must combine:

- Refined light neumorphism as its primary design language.
- Translucent glassmorphism as a secondary material.
- Selective genuine liquid-glass refraction.
- Restrained, functional skeuomorphism.
- Native Windows 11 Mica.
- Carefully designed microinteractions and physically coherent transitions.

The result must feel like a purpose-built desktop creative instrument, not a generic administrative dashboard, conventional website or collection of independently styled components.

This is a component-level and interaction-level redesign, not merely a palette adjustment.

## 2. Mandatory repository inspection

Before modifying the application:

1. Read "DESIGN_SPEC.md".
2. Read all previous redesign specifications, implementation reports, material feasibility documents and verification reports.
## 3. Inspect the complete current frontend implementation.
## 4. Inspect existing Leptos components, stylesheets, design tokens and reactive state management.
## 5. Inspect the Tauri window configuration and native Windows Mica implementation.
## 6. Review architectural constraints, previous performance measurements and outstanding defects.
## 7. Inspect the experimental branch containing the latest redesign.
## 8. Identify reusable components that should be improved rather than replaced.
## 9. Identify existing interactions, keyboard shortcuts and accessibility requirements.

Preserve previous functional improvements.

Do not introduce a second competing design system alongside the existing one.

3. Mandatory design reference research

Retrieve and inspect the actual source code, documentation, implementation examples and applicable licenses of the following repositories:

- Unslop — https://github.com/heydamir/unslop
- Logo Design Skill — https://github.com/kaankiziltug/logo-design-skill
- Emil Kowalski's Design Skills — https://github.com/emilkowalski/skills
- Impeccable — https://github.com/pbakaus/impeccable
- Liquid Glass — https://github.com/gentpan/liquidglass
- Taste Skill and UI Taste Kit, using the exact repositories previously documented in "DESIGN_SPEC.md".

For Liquid Glass, specifically inspect:

- "README.md"
- "lib/liquid-glass.js"
- "lib/components.js"
- "lib/glass-webgl.js"
- "skill/liquid-glass-web/SKILL.md"
- Reference implementations.
- Rendering lifecycle and cleanup requirements.
- Performance characteristics and fallback mechanisms.

Distinguish between:

- Directly reusable implementation techniques.
- Design principles.
- Interaction patterns.
- Experimental technologies.
- Features incompatible with Loreforge's architectural requirements.

Do not invent APIs, compatibility claims or repository findings.

Do not install unnecessary dependencies merely because they appear in the references.

4. Visual hierarchy and material proportions

Use the following approximate proportions as design priorities:

- 65% refined neumorphism.
- 20% glassmorphism and selective liquid-glass effects.
- 15% functional skeuomorphism.

These proportions represent visual emphasis, not literal screen coverage.

Native Mica functions as the underlying window material and is independent of these proportions.

Each material must serve a distinct purpose:

- Neumorphism establishes tactile controls and structural surfaces.
- Glass distinguishes temporary, floating and contextual elements.
- Skeuomorphism communicates specialized creative functions.
- Mica establishes native desktop integration.

Avoid applying every material to every component.

5. Color system

Establish a semantic design-token architecture around the approved lavender visual direction.

### Base surfaces

- Primary surface: "#F2EBF3"
- Secondary lavender: "#EEE7F5"
- Cool lavender: "#E9E4FA"
- Elevated surface: "#F5EFFB"
- Recessed surface: "#E8E0F0"

### Lighting and shadows

- Primary highlight: "#FFFFFF"
- Soft highlight: "#FFF8FF"
- Primary shadow: "#D5C8D8"
- Lavender shadow: "#CFC3DC"

### Glass materials

- Soft glass pink: "#F4D9EE"
- Glass violet: "#DCD5FA"
- Refraction accent: "#BCB1ED"

### Accent and typography

- Primary accent: "#A05BBA"
- Active accent: "#8849A3"
- Primary text: "#40364E"
- Secondary text: "#756780"

### Native window chrome

Use a near-white title bar or an appropriately translucent Mica-compatible variation.

Remove the previously rejected yellow appearance from the title bar and primary toolbar controls.

Extend the palette where necessary for warnings, errors, success states, selections, hyperlinks and accessibility.

Maintain readable contrast. Do not sacrifice legibility to achieve pastel aesthetics.

Avoid hardcoding colors throughout individual modules. Colors, lighting, elevations, radii, durations and material properties must be represented by reusable semantic tokens.

6. Neumorphic component architecture

Build the primary interface around physically coherent raised and recessed surfaces.

Implement consistent variants for:

- Raised buttons.
- Pressed buttons.
- Recessed text inputs.
- Recessed search fields.
- Segmented controls.
- Checkboxes.
- Radio buttons.
- Switches.
- Sliders.
- Dropdown triggers.
- Navigation items.
- Tool selectors.
- Icon buttons.
- Expandable hierarchy rows.
- Toolbar groups.
- Inspector controls.
- Scrollbars.
- Status indicators.

Inactive controls should appear subtly elevated where appropriate.

Selected controls should transition into a recessed or physically pressed state.

Use consistent lighting originating approximately from the upper-left direction, with corresponding softer shadows toward the lower-right.

Avoid excessively blurred, oversized or dark shadows.

A control must never depend exclusively on shadows to communicate its interactive or selected state.

Use color, iconography, text, focus indicators and material transitions to reinforce its meaning.

Repeated controls should not look like independent floating cards. Where appropriate, place grouped controls within a shared recessed surface.

7. Reference material implementation

The approved visual demonstration establishes the following approximate material behavior.

Use it as a reference for the component system, not as production-ready code to copy indiscriminately.

```css
:root {
    --surface: #eee7f5;
    --surface-light: #f5effb;
    --surface-dark: #e8e0f0;

    --shadow-dark: #cfc3dc;
    --shadow-light: #fff8ff;

    --accent: #a05bba;
    --accent-active: #8849a3;

    --text-primary: #40364e;
    --text-secondary: #756780;

    --radius-control: 12px;
    --radius-panel: 17px;
}

.material-raised {
    background: linear-gradient(
        145deg,
        var(--surface-light),
        var(--surface-dark)
    );

    border: none;
    border-radius: var(--radius-control);

    box-shadow:
        5px 5px 11px var(--shadow-dark),
        -5px -5px 11px var(--shadow-light);
}

.material-recessed {
    background: var(--surface);

    box-shadow:
        inset 4px 4px 9px var(--shadow-dark),
        inset -4px -4px 9px var(--shadow-light);
}

.material-pressed {
    color: var(--accent-active);

    box-shadow:
        inset 4px 4px 8px var(--shadow-dark),
        inset -4px -4px 8px var(--shadow-light);
}

.material-glass {
    background: linear-gradient(
        135deg,
        #ffffff88,
        #ffffff30
    );

    border: 1px solid #ffffffcc;
    border-radius: var(--radius-panel);

    backdrop-filter: blur(15px);

    box-shadow:
        0 9px 24px #79609625;
}
```

Refine these values through actual rendered inspection, accessibility testing and performance measurements.

Provide scaled material variants appropriate for compact desktop controls, rather than applying identical shadow distances and corner radii everywhere.

8. Glassmorphism and genuine liquid glass

Glass must be reserved primarily for temporary or elevated interface surfaces:

- Context menus.
- Popovers.
- Command palette.
- Floating tool palettes.
- Temporary inspectors.
- Quick creation menus.
- Dropdown panels.
- Hover previews.
- Modal surfaces where appropriate.

Use subtle edge illumination, layered translucency, restrained tinting and believable depth.

Do not make the entire application a translucent glass panel.

Retain opaque or near-opaque backgrounds for long-form reading, editing, important forms and other content requiring stable contrast.

Where suitable, integrate the actual Liquid Glass rendering techniques from the inspected repository.

Genuine liquid-glass effects should be isolated behind a reusable material abstraction.

Requirements:

- Offline functionality.
- No external CDNs.
- No remote scripts.
- No dependency on external services.
- Correct renderer initialization and disposal.
- No unnecessary continuously running animation loops.
- Appropriate handling of WebGL context loss.
- Reduced-motion compatibility.
- Graceful opaque fallback.
- Correct behavior during window resizing and panel movement.
- Explicit compatibility testing within WebView2.

Distinguish genuine refraction from ordinary CSS backdrop blur.

Do not describe a simulated CSS glass surface as genuine liquid glass.

Do not introduce expensive live refraction into continuously scrolling areas, large editing surfaces or controls repeated hundreds of times.

9. Native Windows Mica

Preserve and integrate the genuine native Windows 11 Mica implementation.

Use supported Tauri and Windows composition APIs.

Do not substitute CSS blur, gradients or simulated transparency for native Mica.

Verify:

- Native window configuration.
- Composition compatibility.
- Appropriate webview transparency.
- Root application surface behavior.
- Window focus and unfocused states.
- Maximized and restored states.
- Window resizing.
- Theme and system setting changes.
- Unsupported operating systems.
- Windows transparency settings.
- Fallback to opaque surfaces.

Mica should remain subtle and should not compromise text contrast or the identity of the lavender material system.

Do not allow opaque root backgrounds to unintentionally conceal the native material.

Document any platform-specific behavior that cannot be verified in the available environment.

## 10. Skeuomorphic creative instruments

Skeuomorphism must be restrained, modern and functional.

Avoid decorative imitation of physical objects that occupies useful workspace without adding meaning.

### Wiki

Introduce:

- Paper-like article surfaces.
- Subtle manuscript-inspired document details.
- Book and tab-inspired navigation elements.
- Recessed metadata controls.
- Refined heading hierarchy.
- Comfortable long-form typography.
- Floating glass formatting and contextual menus.

Avoid excessive textures, artificial paper creases or unnecessary notebook decorations.

### Atlas

Develop a cartographic workstation identity through:

- A restrained engraved compass.
- Tactile measurement controls.
- Metallic or engraved icon details.
- Physical ruler-inspired scale indicators.
- Compact map controls.
- Clear layer hierarchy.
- Floating contextual inspectors.
- Neumorphic zoom buttons and sliders.

The map must remain the dominant visual element.

### Vector editor

Develop an instrument-like drawing environment with:

- Compact tactile tool selectors.
- Recessed tool groups.
- Physically pressed active tool states.
- Clear node-editing controls.
- Floating contextual tool palettes.
- Appropriate selection and transformation indicators.
- Compact property editors.

Selection handles, snapping guides and geometry indicators must prioritize precision and visibility over decoration.

### Timeline and calendars

Use:

- Engraved chronological scales.
- Refined tick markings.
- Mechanical-looking playback or navigation controls where appropriate.
- Recessed track controls.
- Clear temporal hierarchy.
- Compact calendar selectors.
- Visually distinct event markers.

The timeline must feel like a chronological instrument, not a generic spreadsheet.

### Workspace

Use:

- Folder-inspired icons.
- Manuscript and document iconography.
- Refined file hierarchy.
- Compact collapsible navigation.
- Material-consistent workspace controls.

Use a coherent icon family with restrained specialized variants.

## 11. Workspace layout

Redesign the interface around the content rather than permanent interface chrome.

The editing surface, map or timeline should occupy the maximum practical space.

Implement retractable or collapsible:

- Primary navigation sidebar.
- Secondary navigation sidebar.
- Inspector.
- Layer panel.
- Properties panel.
- Tool palettes.
- Formatting toolbar where appropriate.
- Auxiliary workspace panels.

Requirements:

- Persist panel state and dimensions.
- Restore previous layouts after reopening the application.
- Provide keyboard-accessible collapse controls.
- Preserve appropriate minimum dimensions.
- Avoid accidental content obstruction.
- Support both compact laptop displays and larger desktop monitors.
- Allow users to enter a focused editing mode.
- Avoid shrinking or unmounting active editing surfaces unnecessarily.

Collapsed panels should remain discoverable without consuming excessive space.

Use context-sensitive controls instead of permanently displaying every available action.

Move the active workspace directory path out of the top toolbar and into a compact bottom status bar.

Long paths should truncate intelligently and expose the complete value through a tooltip or appropriate interaction.

## 12. Title bar and desktop chrome

Design the application chrome as a genuine desktop environment.

The title bar must:

- Remain visually distinct from the editing workspace.
- Integrate with native Windows behavior.
- Avoid excessive vertical height.
- Preserve window dragging and system controls.
- Maintain compatibility with maximize, minimize and close operations.
- Support high-DPI rendering.
- Avoid interference with native hit-testing.

Distinguish the title bar, menu bar, toolbar and floating surfaces through material, elevation and subtle color differences.

Do not stack multiple thick permanent navigation rows.

## 13. Interaction design

Use the previously approved interaction patterns and Emil Kowalski's actual documented techniques as references.

### Button-to-panel morph

Creation controls such as "+ New" should be capable of transforming into compact creation panels.

The transition should preserve the visual relationship between the source button and destination panel.

### Command palette

Implement or refine a universal command palette accessible through "Ctrl+K".

Support:

- Navigation.
- Article search.
- Commands.
- Creation actions.
- Module-specific tools.
- Keyboard selection.
- Clear shortcut discovery.

Use an elevated translucent material with controlled contrast.

### Kebab menus

Contextual three-dot menus should transform naturally into anchored popovers.

Avoid unnecessarily large generic dropdowns.

### Hierarchical expansion

Folder trees, layer groups, article hierarchies and nested event groups should expand smoothly without destabilizing surrounding layouts.

### Push-back transitions

Use restrained push-back transitions where they communicate navigation depth or focused overlays.

Avoid applying them globally.

### Floating creative palettes

Experiment with compact gooey or morphing tool palettes only where they improve creative workflows.

These are optional enhancements, not mandatory effects.

Do not sacrifice discoverability, accessibility, precision or performance for visual novelty.

## 14. Animation and motion system

Establish reusable motion tokens and transition primitives.

Motion should communicate:

- Cause and effect.
- Hierarchical relationships.
- Material changes.
- Object continuity.
- Selection.
- Expansion and collapse.
- Entry and exit.

Suggested initial duration ranges:

- Immediate control feedback: 80–120 ms.
- Hover transitions: 100–150 ms.
- Material state changes: 120–200 ms.
- Popovers: 150–220 ms.
- Panel expansion: 180–260 ms.
- Morph transitions: 220–350 ms.

Refine these durations through rendered interaction testing.

Use appropriate easing curves and interruption behavior.

Requirements:

- Animations must be interruptible.
- Rapid successive interactions must not create state inconsistencies.
- Respect reduced-motion preferences.
- Avoid layout thrashing.
- Prefer compositor-friendly transforms and opacity where suitable.
- Do not animate large shadows, backdrop filters or expensive geometry indiscriminately.
- Avoid decorative idle animations.
- Do not delay routine user actions to complete an animation.

A polished interface should feel responsive before it feels animated.

## 15. Typography

Create a restrained and coherent typographic hierarchy.

Establish distinct styles for:

- Application chrome.
- Navigation.
- Tool controls.
- Section headings.
- Article titles.
- Article body text.
- Metadata.
- Map labels.
- Timeline labels.
- Status information.

Use appropriate text density for a desktop productivity application.

Avoid enormous headings, oversized labels and excessive spacing characteristic of marketing websites or mobile UI examples.

Ensure comfortable reading during extended writing sessions.

Use locally available or appropriately bundled fonts.

Do not load fonts from external CDNs.

## 16. Anti-patterns and prohibited design approaches

Do not produce:

- A generic SaaS dashboard.
- An administrative interface with pastel colors.
- Excessive unrelated card containers.
- Nested rounded rectangles everywhere.
- Uniform backgrounds that erase material hierarchy.
- Thick borders surrounding every component.
- Decorative gradients without purpose.
- Excessive pill-shaped controls.
- Oversized mobile-style toolbars.
- Arbitrary icon mixtures.
- Low-contrast gray text.
- Fake native effects.
- Unnecessary animations.
- Decorative text or badges that convey no information.
- Unresponsive hover effects.
- Expensive glass filters covering the complete application.
- Visual effects that interfere with map editing or document readability.

Do not confuse neumorphism with putting a shadow on a conventional rectangular interface.

The structure, material transitions and interaction states must collectively establish the visual identity.

## 17. Architecture and implementation constraints

Preserve Loreforge's existing architectural principles:

- Rust.
- Leptos.
- Tauri.
- Offline-first operation.
- Portable Markdown files.
- Local workspace ownership.
- Existing persistence mechanisms.
- Existing data formats.
- Existing functional integrations.

Do not introduce Electron, a second frontend framework or a remote UI runtime.

Do not rewrite the backend merely to support cosmetic changes.

Establish reusable components and material abstractions rather than duplicating styles across modules.

Keep rendering and interaction logic appropriately separated.

Use scoped reactive updates.

Avoid unnecessary remounting, repeated event subscriptions and global reactive invalidation.

All graphical effects, scripts, fonts and resources must work without internet connectivity.

Review dependencies and bundle-size implications before introducing new packages.

## 18. Performance requirements

Loreforge must remain practical on modest laptop hardware, including systems with:

- Intel Core Ultra 5-class processors.
- Integrated graphics.
- 8 GB of RAM.
- 60 Hz displays.

Record baseline performance before major modifications.

Measure:

- Startup time.
- Idle CPU utilization.
- Idle GPU utilization.
- Peak and steady-state memory usage.
- Module switching latency.
- Panel expansion latency.
- Search latency.
- Scrolling responsiveness.
- Editor input responsiveness.
- Atlas navigation responsiveness.
- Vector drawing responsiveness.
- Timeline navigation responsiveness.
- Executable and resource-bundle sizes.

Compare results against the previous implementation.

Investigate meaningful regressions rather than treating visual effects as sufficient justification.

Ensure that closing transient glass surfaces releases associated rendering resources.

Provide configurable visual quality levels if necessary:

- Full material effects.
- Reduced material effects.
- Minimal effects.

The minimal mode must prioritize responsiveness without compromising functionality or basic visual coherence.

## 19. Accessibility

Verify:

- Text contrast.
- Non-text contrast.
- Keyboard navigation.
- Focus visibility.
- Screen-reader labels.
- Logical focus order.
- Accessible names for icon-only controls.
- Reduced-motion behavior.
- High-DPI scaling.
- Color-independent state communication.
- Appropriate interaction target sizes.

Neumorphic shadows must never be the only indication that an element is interactive.

Every major action must remain accessible when advanced graphical effects are unavailable.

Validate against applicable WCAG 2.2 AA criteria.

## 20. Module integration

Apply the design system consistently across:

- Wiki.
- Article editor.
- Article hierarchy.
- Internal links.
- Backlinks.
- Tags and properties.
- Templates.
- Atlas.
- Vector editor.
- Timeline.
- Calendars.
- Workspace management.
- Settings.
- Onboarding.
- Search.
- Command palette.
- Status bar.
- Error dialogs.
- Empty states.
- Loading states.
- Contextual controls.

Do not redesign only the application shell while leaving modules with inconsistent legacy styling.

Maintain the functional identity of each module within a unified design language.

## 21. Functional regression prevention

Verify that the redesign does not reintroduce previous defects, particularly:

- Vector editor flickering when no map exists.
- Broken undo or redo.
- Drawing outside canvas boundaries.
- Inability to select or modify existing vector objects.
- Lost pointer capture.
- Incorrect transformation controls.
- Inconsistent editor state after module switching.
- Unexpected workspace modifications.
- Broken article links.
- Lost timeline or map selections.
- Panel state persistence failures.

Do not conceal functionality defects with visual workarounds.

Preserve user data and transactional integrity.

## 22. Implementation phases

### Phase A — Inspection and design-system consolidation

Inspect the existing application and reference repositories.

Document:

- Existing component architecture.
- Visual inconsistencies.
- Reusable components.
- Material feasibility.
- Performance baseline.
- Migration strategy.

Establish the final semantic token system.

### Phase B — Component implementation

Implement foundational reusable components and material variants.

Create a component gallery or development-only showcase containing every major interactive state:

- Default.
- Hover.
- Pressed.
- Selected.
- Focused.
- Disabled.
- Loading.
- Error.
- Expanded.
- Recessed.
- Elevated.
- Glass.
- Reduced-effects fallback.

Verify the components individually before broad integration.

### Phase C — Workspace and module redesign

Implement the approved workspace layout, collapsible panels, native chrome and module-specific design refinements.

Integrate the material system across all modules.

Preserve existing functionality.

### Phase D — Advanced materials and interactions

Integrate genuine liquid glass where justified.

Refine native Mica behavior.

Implement approved morph transitions, command-palette interactions, contextual controls and restrained motion.

Evaluate performance after each major material addition.

### Phase E — Independent verification and refinement

Render and inspect the actual application.

Run functional, accessibility, performance and visual-regression testing.

Correct discovered regressions and inconsistencies.

Repeat verification after corrections.

## 23. Required rendered inspection

Do not consider successful compilation sufficient evidence of a successful redesign.

Inspect the actual rendered interface.

Capture representative screenshots of:

- Wiki.
- Article editor.
- Atlas.
- Vector editor.
- Timeline.
- Calendar controls.
- Workspace browser.
- Command palette.
- Floating inspectors.
- Creation menus.
- Collapsed layouts.
- Empty states.
- Selected and pressed controls.
- Native Mica behavior where available.

Inspect multiple viewport sizes, including:

- 1280 × 720.
- 1366 × 768.
- 1920 × 1080.
- Higher-DPI configurations where available.

Evaluate usability and visual consistency in realistic editing scenarios rather than only isolated component demonstrations.

Explicitly distinguish synthetic browser previews from genuine Tauri desktop verification.

Do not claim Windows-specific verification unless the application was actually tested on a compatible Windows environment.

## 24. Required deliverables

Create or update:

- "DESIGN_SPEC.md"
- "DESIGN_TOKENS.md"
- "MATERIAL_SYSTEM.md"
- "COMPONENT_CONTRACTS.md"
- "INTERACTION_SPEC.md"
- "WORKSPACE_LAYOUT_SPEC.md"
- "DESIGN_SOURCE_AUDIT.md"
- "MATERIAL_VERIFICATION.md"
- "VISUAL_REGRESSION.md"
- "PERF_METRICS.md"
- "ACCESSIBILITY_AUDIT.md"
- "REDESIGN_IMPLEMENTATION_REPORT.md"

Avoid redundant documents where existing files already fulfill the same purpose. Update authoritative documents rather than maintaining contradictory specifications.

Include representative screenshots and verified performance results.

For experimental effects, document:

- Technical implementation.
- Compatibility.
- Performance cost.
- Known limitations.
- Fallback behavior.
- Remaining verification requirements.

## 25. Branch and release management

Perform all redesign work on the existing experimental redesign branch.

Do not merge into "main".

Do not overwrite the stable release.

Use logically structured commits with clear descriptions.

Build an experimental Windows installer containing the completed redesign and native Mica implementation.

Publish or provide the installer through the repository's appropriate artifact workflow, if available.

Record the exact commit associated with the installer.

Await explicit user approval before merging the redesign into the stable branch.

## 26. Final acceptance criteria

The redesign is successful only when:

1. Loreforge possesses a recognizable and coherent visual identity.
2. The interface visibly resembles a refined neumorphic creative environment rather than a conventional dashboard.
3. Raised and recessed controls communicate their interactive states naturally.
4. Glass effects establish meaningful elevation and context.
5. Specialized creative instruments use restrained functional skeuomorphism.
6. Native Mica remains genuine and appropriately integrated.
7. The editing workspace receives priority over permanent interface chrome.
8. Major panels can collapse and restore reliably.
9. Motion feels responsive, continuous and intentional.
10. All existing modules remain functional.
11. Keyboard accessibility and readable contrast are preserved.
12. Performance remains appropriate for modest laptop hardware.
13. The application operates fully offline.
14. The implementation uses reusable, maintainable architectural primitives.
15. All verification claims are supported by actual evidence.

Do not stop after producing a proposal, mockup, CSS sample or implementation plan.

Execute the redesign, inspect the rendered results, refine the implementation and provide a testable Windows installer.

Where environment limitations prevent particular verification steps, complete all feasible implementation and testing work, explicitly document the remaining limitations, and identify the exact manual verification required.

The final result should feel like a carefully crafted desktop worldbuilding instrument: tactile, calm, precise, elegant and responsive.

