//! UI-only preferences. No workspace paths, article content or Git data.
use leptos::prelude::*;

const KEY: &str = "loreforge.appearance.v1";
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
        appearance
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
    view! {
        <div class="lf-appearance">
            <label>"Appearance"
                <select prop:value=move || appearance.theme.get()
                    on:change=move |e| {
                        let value = event_target_value(&e);
                        if matches!(value.as_str(), "light" | "dark" | "system") {
                            appearance.theme.set(value);
                        }
                    }>
                    <option value="light">"Light"</option>
                    <option value="dark">"Dark"</option>
                    <option value="system">"System"</option>
                </select>
            </label>
            <label>"Light title tint"
                <select prop:value=move || appearance.title.get().to_string()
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
            <label><input type="checkbox" prop:checked=move || appearance.performance.get()
                on:change=move |e| appearance.performance.set(event_target_checked(&e))/>"Performance mode"</label>
            <label><input type="checkbox" disabled=move || appearance.performance.get()
                prop:checked=move || appearance.translucent.get()
                on:change=move |e| appearance.translucent.set(event_target_checked(&e))/>"Subtle translucent chrome (no blur)"</label>
            <label><input type="checkbox" prop:checked=move || appearance.reduced.get()
                on:change=move |e| appearance.reduced.set(event_target_checked(&e))/>"Reduce motion"</label>
            <label>"Navigator width"
                <input type="range" min="180" max="340" step="2" prop:value=move || appearance.nav.get()
                    on:input=move |e| {
                        if let Ok(width) = event_target_value(&e).parse::<u32>() {
                            appearance.nav.set(width.clamp(180, 340));
                        }
                    }/>
                <output>{move || format!("{} px", appearance.nav.get())}</output>
            </label>
            <label>"Inspector width"
                <input type="range" min="240" max="360" step="2" prop:value=move || appearance.inspector.get()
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
