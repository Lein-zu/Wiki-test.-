//! Separate executable target. The production main never imports this module.
#[path = "../src/material/mod.rs"]
mod material;

use leptos::prelude::*;
use material::*;

fn name(id: &str, label: &str) -> Name {
    Name::new(id, label)
}

fn flag(value: bool) -> Signal<bool> {
    Signal::derive(move || value)
}

fn message(value: &'static str) -> Signal<String> {
    Signal::derive(move || value.to_owned())
}

fn noop() -> Callback<()> {
    Callback::new(|()| {})
}

#[component]
fn Gallery() -> impl IntoView {
    let theme = RwSignal::new("light".to_string());
    let performance = RwSignal::new(false);
    let motion = RwSignal::new(false);
    let transparency = RwSignal::new(true);
    let count = RwSignal::new(0_u32);
    let busy = RwSignal::new(false);
    let mode = RwSignal::new("read");
    let bulk = RwSignal::new(false);
    let active = RwSignal::new(true);
    let search = RwSignal::new("Fenward".to_string());
    let slug = RwSignal::new("Invalid slug".to_string());
    let note = RwSignal::new("# Reed Compact\n\nDraft text.".to_string());
    let radio = RwSignal::new("metric");
    let choice = RwSignal::new("atlas".to_string());
    let width = RwSignal::new(222_i32);
    let commits = RwSignal::new(0_u32);
    let expanded = RwSignal::new(true);
    let inspector = RwSignal::new(true);
    let floating = RwSignal::new(false);
    let attempts = RwSignal::new(0_u32);
    let invalid = Signal::derive(move || {
        slug.with(|s| s.is_empty() || !s.bytes().all(|c| c.is_ascii_lowercase() || c == b'-'))
    });
    let change_count = Callback::new(move |()| count.update(|v| *v += 1));
    view! {
        <main class="lf-material-host material-gallery" data-theme=move || theme.get()
            data-performance=move || performance.get().to_string()
            data-motion=move || if motion.get() { "reduced" } else { "system" }
            data-transparency=move || if transparency.get() { "allowed" } else { "reduced" }
            data-material="opaque">
            <header class="gallery-header">
                <div><h1>"Loreforge · Component gallery"</h1><p>"Development preview · Local sample controls"</p></div>
                <div class="gallery-settings">
                    <SelectField name=name("theme","Theme") value=theme.into()
                        options=vec![("light".into(),"Light".into()),("dark".into(),"Dark".into()),("system".into(),"System".into())]
                        change=Callback::new(move |v| theme.set(v))/>
                    <Choice name=name("performance","Minimal effects") kind=ChoiceKind::Checkbox
                        checked=performance.into() change=Callback::new(move |v| performance.set(v))/>
                    <Choice name=name("motion","Reduce motion") kind=ChoiceKind::Checkbox
                        checked=motion.into() change=Callback::new(move |v| motion.set(v))/>
                    <Choice name=name("transparency","Allow tint") kind=ChoiceKind::Switch
                        checked=transparency.into() change=Callback::new(move |v| transparency.set(v))/>
                </div>
            </header>
            <div class="gallery-grid">
                <section class="gallery-section">
                    <h2>"Actions and state"</h2>
                    <Group name=name("actions","Actions") surface=Surface::Flat density=Density::Regular>
                        <Action name=name("normal","Open article") surface=Surface::Raised intent=Intent::Normal state=ButtonState::default() activate=change_count/>
                        <Action name=name("primary","New article") surface=Surface::Raised intent=Intent::Primary state=ButtonState::default() icon=Icon::Add activate=change_count/>
                        <Action name=name("search-icon","Search articles") surface=Surface::Raised intent=Intent::Normal state=ButtonState::default() icon=Icon::Search icon_only=true activate=change_count/>
                        <Action name=name("danger","Remove") surface=Surface::Raised intent=Intent::Danger state=ButtonState::default() activate=change_count/>
                        <Action name=name("disabled","Undo") surface=Surface::Raised intent=Intent::Normal
                            state=ButtonState {disabled:Some(flag(true)),..Default::default()} activate=change_count/>
                    </Group>
                    <Group name=name("async-actions","Operation state") surface=Surface::Well density=Density::Compact>
                        <Action name=name("save","Save article").described_by("save-description")
                            surface=Surface::Raised intent=Intent::Primary
                            state=ButtonState {busy:Some(busy.into()),..Default::default()}
                            activate=Callback::new(move |()| {count.update(|v| *v += 1); busy.set(true);})/>
                        <Action name=name("resolve","Complete operation") surface=Surface::Flat intent=Intent::Normal
                            state=ButtonState {disabled:Some(Signal::derive(move || !busy.get())),..Default::default()}
                            activate=Callback::new(move |()| busy.set(false))/>
                    </Group>
                    <p id="save-description">{move || if busy.get() {"Saving…"} else {"Ready to save"}}</p>
                    <output id="action-count" aria-live="polite">{move || format!("Activations: {}",count.get())}</output>
                    <h2>"View and tool selection"</h2>
                    <Group name=name("view","Article view") surface=Surface::Well density=Density::Compact>
                        {[("edit","Edit"),("read","Read"),("split","Split")].into_iter().map(|(key,label)| {
                            view! {
                                <Action name=name(key,label) surface=Surface::Flat intent=Intent::Normal
                                    state=ButtonState {pressed:Some(Signal::derive(move || mode.get() == key)),..Default::default()}
                                    activate=Callback::new(move |()| mode.set(key))/>
                            }
                        }).collect_view()}
                        <Action name=name("blocked-selected","Locked tool") surface=Surface::Flat intent=Intent::Normal
                            state=ButtonState {pressed:Some(flag(true)),disabled:Some(flag(true)),..Default::default()} activate=noop()/>
                    </Group>
                    <Group name=name("instruments","Measurement tools") surface=Surface::Instrument density=Density::Compact>
                        <Action name=name("fit","Fit map") surface=Surface::Instrument intent=Intent::Normal
                            icon=Icon::Compass state=ButtonState::default() activate=change_count/>
                        <span class="gallery-scale">"100 px ≈ 54.29 leagues"</span>
                    </Group>
                </section>
                <section class="gallery-section">
                    <h2>"Fields and forms"</h2>
                    <form class="gallery-form" on:submit=move |ev| {
                        ev.prevent_default();
                        if !invalid.get_untracked() { attempts.update(|v| *v += 1); }
                    }>
                        <TextField name=name("article-search","Article search") search=true value=search.into()
                            change=Callback::new(move |raw| search.set(raw))/>
                        <TextField name=name("slug","Article slug").described_by("slug-error") value=slug.into()
                            invalid=invalid required=true form_name="slug".to_string()
                            change=Callback::new(move |raw| slug.set(raw))/>
                        <span class=move || if invalid.get() {"gallery-error"} else {"gallery-valid"} id="slug-error">{move || if invalid.get() {"Use lowercase letters and hyphens."} else {"Valid slug"}}</span>
                        <Action name=name("submit","Validate article") surface=Surface::Raised intent=Intent::Primary
                            state=ButtonState::default() submit=true activate=noop()/>
                        <output id="submit-count">{move || format!("Valid submissions: {}",attempts.get())}</output>
                    </form>
                    <Manuscript name=name("manuscript","Manuscript") value=note.into() change=Callback::new(move |v| note.set(v))/>
                    <TextField name=name("readonly","Stable ID") value=message("article-fenward") readonly=true change=Callback::new(|_| {})/>
                    <TextField name=name("disabled-field","Unavailable property") value=message("Read only") disabled=flag(true) change=Callback::new(|_| {})/>
                    <SelectField name=name("module","Module") value=choice.into()
                        options=vec![("wiki".into(),"Wiki".into()),("atlas".into(),"Atlas".into()),("vector".into(),"Vector".into())]
                        change=Callback::new(move |v| choice.set(v))/>
                </section>
                <section class="gallery-section">
                    <h2>"Native choices and navigation"</h2>
                    <Group name=name("navigation","Article rows") surface=Surface::Flat density=Density::Compact>
                        <Choice name=name("bulk","Bulk select Fenward") kind=ChoiceKind::Checkbox checked=bulk.into()
                            change=Callback::new(move |v| bulk.set(v))/>
                        <Action name=name("article-row","Fenward") surface=Surface::Flat intent=Intent::Normal
                            state=ButtonState {current:Some(active.into()),..Default::default()}
                            activate=Callback::new(move |()| active.set(true))/>
                        <Action name=name("close-row","Close Fenward") surface=Surface::Flat intent=Intent::Normal
                            state=ButtonState::default() icon=Icon::Close icon_only=true
                            activate=Callback::new(move |()| active.set(false))/>
                    </Group>
                    <Group name=name("unit","Map units") surface=Surface::Well density=Density::Compact>
                        {[("metric","Metric"),("fictional","Fictional")].into_iter().map(|(key,label)| view! {
                            <Choice name=name(key,label) kind=ChoiceKind::Radio group="units".to_string() value=key.to_string()
                                checked=Signal::derive(move || radio.get() == key)
                                change=Callback::new(move |checked| if checked {radio.set(key);})/>
                        }).collect_view()}
                    </Group>
                    <Choice name=name("locked-choice","Unavailable layer") kind=ChoiceKind::Checkbox checked=flag(true)
                        disabled=flag(true) change=Callback::new(|_| {})/>
                    <Slider name=name("width","Navigator width") range=RangeSpec {min:180,max:340,step:2,unit:"px"}
                        value=width.into() preview=Callback::new(move |v| width.set(v))
                        commit=Callback::new(move |v| {width.set(v); commits.update(|n| *n+=1);})/>
                    <output id="commits">{move || format!("Committed changes: {}",commits.get())}</output>
                    <ScrollRegion name=name("articles","Article list")>
                        <ul class="gallery-list">
                            <li>"Amber Quay"</li><li>"Bell Calendar"</li><li>"Fenward"</li><li>"Glassbreak"</li>
                            <li>"Lantern Route"</li><li>"Old Weir"</li><li>"The Reed Compact"</li><li>"West Sere"</li>
                        </ul>
                    </ScrollRegion>
                </section>
                <section class="gallery-section">
                    <h2>"Groups, inspector and overlays"</h2>
                    <Disclosure name=name("layers","Layers and groups") open=expanded.into()
                        toggle=Callback::new(move |v| expanded.set(v))>
                        <Choice name=name("layer","Map layer") kind=ChoiceKind::Checkbox checked=bulk.into()
                            change=Callback::new(move |v| bulk.set(v))/>
                    </Disclosure>
                    <Action name=name("inspector-toggle","Inspector") surface=Surface::Raised intent=Intent::Normal
                        state=ButtonState {expanded:Some(inspector.into()),..Default::default()} controls="inspector".to_string()
                        activate=Callback::new(move |()| inspector.update(|v| *v = !*v))/>
                    <Group name=name("inspector","Properties") surface=Surface::Paper density=Density::Compact visible=Signal::derive(move || inspector.get())>
                        <TextField name=name("property","Province name") value=search.into() change=Callback::new(move |v| search.set(v))/>
                    </Group>
                    <div class="gallery-overlay-sample">
                        <Action name=name("floating-toggle","Contextual inspector") surface=Surface::Raised intent=Intent::Normal
                            controls="floating".to_string() state=ButtonState {expanded:Some(floating.into()),..Default::default()}
                            activate=Callback::new(move |()| floating.update(|v| *v = !*v))/>
                        <FloatingSurface name=name("floating","Contextual inspector") visible=floating.into() glass=true>
                            <p>"Transient tinted surface. No refraction."</p>
                            <p>"Selected feature: Fenward"</p>
                        </FloatingSurface>
                    </div>
                    <QuickPopover name=name("quick","Quick tools") glass=true>
                        <p>"Drawing modes"</p>
                        <Action name=name("quick-select","Select") surface=Surface::Flat intent=Intent::Normal state=ButtonState::default() activate=change_count/>
                        <Action name=name("quick-nodes","Nodes") surface=Surface::Flat intent=Intent::Normal state=ButtonState::default() activate=change_count/>
                    </QuickPopover>
                    <Modal name=name("modal","Open confirmation")>
                        <h2>"Confirm selection"</h2><p>"A modal has an opaque reading surface and native focus isolation."</p>
                    </Modal>
                </section>
                <section class="gallery-section">
                    <h2>"Feedback"</h2>
                    <Feedback name=name("empty","Empty state") severity=Severity::Normal message=message("No matching articles. Clear the filter.")/>
                    <Action name=name("clear-search","Clear filter") surface=Surface::Raised intent=Intent::Normal state=ButtonState::default()
                        activate=Callback::new(move |()| search.set(String::new()))/>
                    <Feedback name=name("loading","Loading state") severity=Severity::Normal message=message("Loading map…")/>
                    <Feedback name=name("success","Success state") severity=Severity::Success message=message("Saved locally.")/>
                    <Feedback name=name("warning","Warning state") severity=Severity::Warning message=message("Historical view · read only.")/>
                    <Feedback name=name("error","Error state") severity=Severity::Error message=message("Save refused. Your draft remains available.")/>
                    <Action name=name("retry","Retry save") surface=Surface::Raised intent=Intent::Normal state=ButtonState::default() activate=change_count/>
                </section>
            </div>
        </main>
    }
}

fn main() {
    leptos::mount::mount_to_body(Gallery);
}
