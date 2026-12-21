//! Non-document chrome. Keep the original appearance record byte-compatible.
use leptos::prelude::*;
use web_sys::PointerEvent;

use crate::workbench::Appearance;

const KEY: &str = "loreforge.panels.v1";

#[derive(Clone, Copy)]
pub(crate) struct Panels {
    pub rail: RwSignal<bool>,
    pub help: RwSignal<bool>,
    pub context: RwSignal<bool>,
    pub dates: RwSignal<bool>,
    pub auto_hide: RwSignal<bool>,
    pub glass: RwSignal<bool>,
    pub status: RwSignal<bool>,
    pub drawing: RwSignal<bool>,
    pub sections: Sections,
}

impl Panels {
    pub fn new() -> Self {
        let saved = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(KEY).ok().flatten())
            .unwrap_or_default();
        let mut values = saved.split('|');
        let panels = Self {
            rail: RwSignal::new(values.next() != Some("0")),
            help: RwSignal::new(values.next() != Some("0")),
            context: RwSignal::new(values.next() != Some("0")),
            dates: RwSignal::new(values.next() != Some("0")),
            auto_hide: RwSignal::new(values.next() == Some("1")),
            glass: RwSignal::new(values.next() == Some("1")),
            status: RwSignal::new(values.next() != Some("0")),
            drawing: RwSignal::new(values.next() != Some("0")),
            sections: Sections::new(),
        };
        Effect::new(move |_| {
            let record = [
                panels.rail,
                panels.help,
                panels.context,
                panels.dates,
                panels.auto_hide,
                panels.glass,
                panels.status,
                panels.drawing,
            ]
            .map(|flag| if flag.get() { "1" } else { "0" })
            .join("|");
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item(KEY, &record);
            }
        });
        panels
    }
}

// Only known section keys are read; unknown or malformed values are ignored.
const SECTION_KEY: &str = "loreforge.sections.v1";
#[derive(Clone, Copy)]
pub(crate) struct Sections {
    pub wiki_properties: RwSignal<bool>,
    pub atlas_settings: RwSignal<bool>,
    pub atlas_layers: RwSignal<bool>,
    pub vector_layers: RwSignal<bool>,
    pub vector_properties: RwSignal<bool>,
    pub timeline_tracks: RwSignal<bool>,
    pub timeline_records: RwSignal<bool>,
    pub calendar: RwSignal<bool>,
}
impl Sections {
    fn new() -> Self {
        let prior = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(SECTION_KEY).ok().flatten())
            .unwrap_or_default();
        let read = |key: &str, default| {
            RwSignal::new(
                prior
                    .split('|')
                    .filter_map(|entry| entry.split_once('='))
                    .find_map(|(name, value)| (name == key).then_some(value))
                    .and_then(|value| match value {
                        "0" => Some(false),
                        "1" => Some(true),
                        _ => None,
                    })
                    .unwrap_or(default),
            )
        };
        let sections = Self {
            wiki_properties: read("wiki-properties", false),
            atlas_settings: read("atlas-settings", false),
            atlas_layers: read("atlas-layers", false),
            vector_layers: read("vector-layers", false),
            vector_properties: read("vector-properties", true),
            timeline_tracks: read("timeline-tracks", false),
            timeline_records: read("timeline-records", true),
            calendar: read("calendar", false),
        };
        Effect::new(move |_| {
            let record = [
                ("wiki-properties", sections.wiki_properties),
                ("atlas-settings", sections.atlas_settings),
                ("atlas-layers", sections.atlas_layers),
                ("vector-layers", sections.vector_layers),
                ("vector-properties", sections.vector_properties),
                ("timeline-tracks", sections.timeline_tracks),
                ("timeline-records", sections.timeline_records),
                ("calendar", sections.calendar),
            ]
            .map(|(key, flag)| format!("{key}={}", u8::from(flag.get())))
            .join("|");
            if let Ok(Some(storage)) = window().local_storage() {
                if storage.get_item(SECTION_KEY).ok().flatten().as_deref() != Some(record.as_str())
                {
                    let _ = storage.set_item(SECTION_KEY, &record);
                }
            }
        });
        sections
    }
}

// The summary's native keyboard activation dispatches a click. Control the
// open attribute synchronously instead of retaining an asynchronous toggle
// listener that can run after Leptos has disposed a conditional section.
pub(crate) fn toggle_section(flag: RwSignal<bool>, ev: &web_sys::MouseEvent) {
    ev.prevent_default();
    flag.update(|open| *open = !*open);
}

#[derive(Clone, Copy)]
pub(crate) struct InspectorToggle(pub Callback<()>);

#[component]
pub(crate) fn PanelOptions(panels: Panels) -> impl IntoView {
    let option = |id: &'static str, text: &'static str, flag: RwSignal<bool>| {
        view! {
            <crate::material::Choice name=crate::material::Name::new(id,text)
                kind=crate::material::ChoiceKind::Checkbox checked=flag.into()
                change=Callback::new(move |value| flag.set(value))/>
        }
    };
    view! {
        <div class="lf-panel-options" role="group" aria-label="Workspace panels">
            {option("lf-panel-rail","Module rail", panels.rail)}
            {option("lf-panel-help","Tutorial bar", panels.help)}
            {option("lf-panel-context","Tabs, map tools and filters", panels.context)}
            {option("lf-panel-dates","Historical date and validity", panels.dates)}
            {option("lf-panel-status","Workspace path and status", panels.status)}
            {option("lf-panel-auto","Auto-hide main toolbar", panels.auto_hide)}
            <small>"Move to the title or tab into it to reveal the toolbar. Focus temporarily hides panels."</small>
        </div>
    }
}

// A drag moves only the guide. Commit the width on release, so drawing buffers
// and the persisted record are not rebuilt for each pointer sample.
#[component]
pub(crate) fn Divider(navigator: bool) -> impl IntoView {
    let appearance = expect_context::<Appearance>();
    let (width, min, max, direction, label) = if navigator {
        (appearance.nav, 180, 340, 1, "Resize navigator")
    } else {
        (appearance.inspector, 240, 360, -1, "Resize inspector")
    };
    let drag = StoredValue::new_local(None::<(i32, i32, i32)>);
    let guide = RwSignal::new(0);
    let handle = NodeRef::<leptos::html::Div>::new();
    let clamp = move |value: i32| value.clamp(min, max) & !1;
    let update = move |event: PointerEvent, finish: bool| {
        if let Some((id, x, start)) = drag.get_value() {
            if id == event.pointer_id() {
                let next = clamp(start + direction * (event.client_x() - x));
                if finish {
                    drag.set_value(None);
                    guide.set(0);
                    width.set(next as u32);
                } else {
                    guide.set((next - start) * direction);
                }
            }
        }
    };
    view! {
        <div class="lf-divider" class:lf-left=move || navigator node_ref=handle
            role="separator" aria-orientation="vertical" tabindex="0" aria-label=label
            aria-valuemin=min aria-valuemax=max aria-valuenow=move || width.get()
            style=move || format!("transform:translateX({}px)",guide.get())
            on:pointerdown=move |ev: PointerEvent| {
                if ev.button() != 0 || !ev.is_primary() { return; }
                if let Some(node) = handle.get_untracked() {
                    if node.set_pointer_capture(ev.pointer_id()).is_ok() {
                        drag.set_value(Some((ev.pointer_id(),ev.client_x(),width.get_untracked() as i32)));
                    }
                }
            }
            on:pointermove=move |ev| update(ev,false)
            on:pointerup=move |ev| update(ev,true)
            on:lostpointercapture=move |_: PointerEvent| { drag.set_value(None); guide.set(0); }
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                let step = if ev.shift_key() { 20 } else { 2 };
                let current = width.get_untracked() as i32;
                let next = match ev.key().as_str() {
                    "ArrowLeft" => current - direction * step,
                    "ArrowRight" => current + direction * step,
                    "Home" => min,
                    "End" => max,
                    _ => return,
                };
                ev.prevent_default();
                width.set(clamp(next) as u32);
            }></div>
    }
}
