//! UI-only preferences. No workspace paths, article content or Git data.
use leptos::prelude::*;
use serde::Deserialize;
use wasm_bindgen_futures::spawn_local;

use crate::api;

const KEY: &str = "loreforge.appearance.v1";
const MICA_KEY: &str = "loreforge.mica.v1";

#[derive(Deserialize)]
struct MicaReply {
    active: bool,
    message: String,
}
const TITLES: [&str; 8] = [
    "#FFFFFF", "#FFF4CE", "#FFFAFA", "#FAEBD7", "#FCF5E5", "#FFF5EE", "#F6F1F4", "#F1F9EC",
];

#[derive(Clone, Copy)]
pub(crate) struct Appearance {
    pub theme: RwSignal<String>,
    pub title: RwSignal<usize>,
    pub performance: RwSignal<bool>,
    pub reduced: RwSignal<bool>,
    pub nav: RwSignal<u32>,
    pub inspector: RwSignal<u32>,
    pub nav_open: RwSignal<bool>,
    pub inspector_open: RwSignal<bool>,
    pub translucent: RwSignal<bool>,
    pub toolbar_open: RwSignal<bool>,
    pub mica: RwSignal<bool>,
    pub mica_active: RwSignal<bool>,
    pub mica_message: RwSignal<String>,
}

impl Appearance {
    pub fn new() -> Self {
        let saved = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(KEY).ok().flatten())
            .unwrap_or_default();
        let mut fields = saved.split('|');
        let theme = match fields.next() {
            Some("system") => "system",
            Some("dark") => "dark",
            _ => "light",
        };
        let title = fields
            .next()
            .and_then(|s| s.parse::<usize>().ok())
            .filter(|n| *n < TITLES.len())
            .unwrap_or(2);
        let performance = fields.next() == Some("1");
        let reduced = fields.next() == Some("1");
        let nav = fields
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(222)
            .clamp(180, 340);
        let inspector = fields
            .next()
            .and_then(|s| s.parse::<u32>().ok())
            .unwrap_or(264)
            .clamp(240, 360);
        let nav_open = fields.next() != Some("0");
        let inspector_open = fields.next() != Some("0");
        let translucent = fields.next() == Some("1");
        let toolbar_open = fields.next() != Some("0");
        let mica = window()
            .local_storage()
            .ok()
            .flatten()
            .and_then(|storage| storage.get_item(MICA_KEY).ok().flatten())
            .as_deref()
            != Some("0");
        let appearance = Self {
            theme: RwSignal::new(theme.into()),
            title: RwSignal::new(title),
            performance: RwSignal::new(performance),
            reduced: RwSignal::new(reduced),
            nav: RwSignal::new(nav),
            inspector: RwSignal::new(inspector),
            nav_open: RwSignal::new(nav_open),
            inspector_open: RwSignal::new(inspector_open),
            translucent: RwSignal::new(translucent),
            toolbar_open: RwSignal::new(toolbar_open),
            mica: RwSignal::new(mica),
            mica_active: RwSignal::new(false),
            mica_message: RwSignal::new("Checking native window composition…".into()),
        };
        Effect::new(move |_| {
            let value = format!(
                "{}|{}|{}|{}|{}|{}|{}|{}|{}|{}",
                appearance.theme.get(),
                appearance.title.get(),
                u8::from(appearance.performance.get()),
                u8::from(appearance.reduced.get()),
                appearance.nav.get(),
                appearance.inspector.get(),
                u8::from(appearance.nav_open.get()),
                u8::from(appearance.inspector_open.get()),
                u8::from(appearance.translucent.get()),
                u8::from(appearance.toolbar_open.get())
            );
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item(KEY, &value);
            }
        });
        Effect::new(move |_| {
            let value = if appearance.mica.get() { "1" } else { "0" };
            if let Ok(Some(storage)) = window().local_storage() {
                let _ = storage.set_item(MICA_KEY, value);
            }
        });
        appearance.bind_mica();
        appearance
    }

    fn bind_mica(self) {
        let refresh = RwSignal::new(0u32);
        let busy = RwSignal::new(false);
        // Recheck system settings when returning from Windows Settings, without
        // a timer or a per-frame update. DWM also handles its own inactive state.
        let focus = window_event_listener(leptos::ev::focus, move |_| {
            refresh.update(|value| *value = value.wrapping_add(1));
        });
        on_cleanup(move || focus.remove());
        Effect::new(move |_| {
            let mica = self.mica.get();
            let performance = self.performance.get();
            refresh.get();
            if !mica || performance {
                self.mica_active.set(false);
            }
            if busy.get_untracked() {
                return;
            }
            busy.set(true);
            spawn_local(async move {
                loop {
                    let requested = (
                        self.mica.get_untracked() && !self.performance.get_untracked(),
                        refresh.get_untracked(),
                    );
                    let result = api::call::<MicaReply>(
                        "set_native_mica",
                        serde_json::json!({"enabled": requested.0}),
                    )
                    .await;
                    let latest = (
                        self.mica.get_untracked() && !self.performance.get_untracked(),
                        refresh.get_untracked(),
                    );
                    if latest != requested {
                        continue;
                    }
                    match result {
                        Ok(result) => {
                            self.mica_active.set(requested.0 && result.active);
                            self.mica_message.set(result.message);
                        }
                        Err(error) => {
                            self.mica_active.set(false);
                            self.mica_message
                                .set(format!("Native Mica unavailable: {error}"));
                        }
                    }
                    busy.set(false);
                    break;
                }
            });
        });
    }

    pub fn material(self) -> &'static str {
        if self.performance.get() {
            "opaque"
        } else if self.mica.get() {
            if self.mica_active.get() {
                "mica"
            } else {
                "opaque"
            }
        } else if self.translucent.get() {
            "tinted"
        } else {
            "opaque"
        }
    }

    pub fn style(self) -> String {
        format!(
            "--lf-light-title:{};--lf-nav-width:{}px;--lf-inspector-width:{}px",
            TITLES[self.title.get()],
            self.nav.get(),
            self.inspector.get()
        )
    }
}

#[component]
pub(crate) fn AppearanceControls(appearance: Appearance) -> impl IntoView {
    let panels = expect_context::<crate::panels::Panels>();
    view! {
        <div class="lf-appearance">
            <crate::material::SelectField name=crate::material::Name::new("lf-theme","Appearance")
                value=appearance.theme.into()
                options=vec![("light".into(),"Light".into()),("dark".into(),"Dark".into()),("system".into(),"System".into())]
                change=Callback::new(move |value:String| {
                    if matches!(value.as_str(), "light" | "dark" | "system") {appearance.theme.set(value);}
                })/>
            <label>"Light title tint"
                <select class:lf-control=true data-surface="well" prop:value=move || appearance.title.get().to_string()
                    on:change=move |e| {
                        if let Ok(index) = event_target_value(&e).parse::<usize>() {
                            if index < TITLES.len() { appearance.title.set(index); }
                        }
                    }>
                    <option value="0">"White"</option>
                    <option value="1">"Pale Gold"</option>
                    <option value="2">"Snow"</option>
                    <option value="3">"Antique White"</option>
                    <option value="4">"Ivory"</option>
                    <option value="5">"Seashell"</option>
                    <option value="6">"Lavender Gray"</option>
                    <option value="7">"Sage"</option>
                </select>
            </label>
            <label><input class:lf-native-choice=true type="checkbox" prop:checked=move || appearance.performance.get()
                on:change=move |e| appearance.performance.set(event_target_checked(&e))/>"Performance mode"</label>
            <label><input class:lf-native-choice=true type="checkbox" disabled=move || appearance.performance.get()
                prop:checked=move || appearance.mica.get()
                on:change=move |e| appearance.mica.set(event_target_checked(&e))/>"Native Windows Mica"</label>
            <small role="status">{move || {
                if appearance.performance.get() {
                    "Native Mica is suspended in performance mode.".into()
                } else {
                    appearance.mica_message.get()
                }
            }}</small>
            <label><input class:lf-native-choice=true type="checkbox" disabled=move || appearance.performance.get() || appearance.mica.get()
                prop:checked=move || appearance.translucent.get()
                on:change=move |e| appearance.translucent.set(event_target_checked(&e))/>"Subtle translucent chrome (no blur)"</label>
            <label><input class:lf-native-choice=true type="checkbox" prop:checked=move || appearance.reduced.get()
                on:change=move |e| appearance.reduced.set(event_target_checked(&e))/>"Reduce motion"</label>
            <label><input class:lf-native-choice=true type="checkbox" disabled=move || appearance.performance.get() || appearance.reduced.get()
                prop:checked=move || panels.glass.get()
                on:change=move |e| panels.glass.set(event_target_checked(&e))/>"Liquid glass (experimental)"</label>
            <small>"For compact menus and commands on compatible displays. Solid when motion or transparency is reduced."</small>
            <label>"Navigator width"
                <input class:lf-native-choice=true type="range" min="180" max="340" step="2" prop:value=move || appearance.nav.get()
                    on:input=move |e| {
                        if let Ok(width) = event_target_value(&e).parse::<u32>() {
                            appearance.nav.set(width.clamp(180, 340));
                        }
                    }/>
                <output>{move || format!("{} px", appearance.nav.get())}</output>
            </label>
            <label>"Inspector width"
                <input class:lf-native-choice=true type="range" min="240" max="360" step="2" prop:value=move || appearance.inspector.get()
                    on:input=move |e| {
                        if let Ok(width) = event_target_value(&e).parse::<u32>() {
                            appearance.inspector.set(width.clamp(240, 360));
                        }
                    }/>
                <output>{move || format!("{} px", appearance.inspector.get())}</output>
            </label>
            <small>"Title tint applies to the workspace identity row. Native window decorations remain under system control."</small>
        </div>
    }
}
