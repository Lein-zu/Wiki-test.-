//! Production layout and preferences. No workspace mutations or application IPC.
use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::JsCast;
use web_sys::Element;

#[rustfmt::skip]
#[path = "../../design/phase03/lab/kit.rs"]
#[allow(dead_code)]
pub(crate) mod kit;
pub(crate) use kit::Icon;

#[derive(Clone, Copy, Default, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Geometry {
    left: bool,
    right: bool,
    left_width: Option<i32>,
    right_width: Option<i32>,
}

#[derive(Clone, Serialize, Deserialize)]
#[serde(default)]
pub(crate) struct Preferences {
    pub motion: bool,
    pub opaque: bool,
    pub compact: bool,
    pub remember: bool,
    pub paper: String,
}
impl Default for Preferences {
    fn default() -> Self {
        Self {
            motion: false,
            opaque: false,
            compact: false,
            remember: true,
            paper: "Georgia".into(),
        }
    }
}

fn storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}
fn read<T: serde::de::DeserializeOwned + Default>(key: &str) -> Option<T> {
    match storage()?.get_item(key).ok()? {
        Some(raw) => serde_json::from_str(&raw).ok(),
        None => Some(T::default()),
    }
}
fn write<T: Serialize>(key: &str, value: &T) -> bool {
    if let (Some(s), Ok(json)) = (storage(), serde_json::to_string(value)) {
        return s.set_item(key, &json).is_ok();
    }
    false
}
const PREFS: &str = "loreforge.presentation.v1";

#[derive(Clone, Copy)]
pub(crate) struct Layout {
    geometry: RwSignal<Geometry>,
    focus: RwSignal<bool>,
    pub canvas_focus: RwSignal<bool>,
    narrow: RwSignal<bool>,
    reveal: RwSignal<Option<bool>>,
    key: RwSignal<String>,
    pub preferences: RwSignal<Preferences>,
    pub profile_error: RwSignal<bool>,
    pub layout_error: RwSignal<bool>,
}
impl Layout {
    pub fn new(path: Signal<String>) -> Self {
        let prefs = read::<Preferences>(PREFS);
        let this = Self {
            geometry: RwSignal::new(Geometry::default()),
            focus: RwSignal::new(false),
            canvas_focus: RwSignal::new(false),
            narrow: RwSignal::new(Self::narrow_window()),
            reveal: RwSignal::new(None),
            key: RwSignal::new(String::new()),
            profile_error: RwSignal::new(prefs.is_none()),
            layout_error: RwSignal::new(false),
            preferences: RwSignal::new(prefs.unwrap_or_default()),
        };
        Effect::new(move |_| {
            let path = path.get();
            let key = format!("loreforge.layout.v1/{path}");
            let geometry = if !path.is_empty() && this.preferences.get_untracked().remember {
                read(&key)
            } else {
                Some(Geometry::default())
            };
            this.layout_error.set(geometry.is_none());
            this.geometry.set(geometry.unwrap_or_default());
            this.key
                .set(if path.is_empty() { String::new() } else { key });
            this.focus.set(false);
            this.canvas_focus.set(false);
            this.reveal.set(None);
        });
        // A failed initial read must not silently replace the stored profile.
        Effect::new(move |previous: Option<()>| {
            let current = this.preferences.get();
            if previous.is_some() {
                this.profile_error.set(!write(PREFS, &current));
            }
        });
        let resize = leptos::prelude::window_event_listener(leptos::ev::resize, move |_| {
            this.narrow.set(Self::narrow_window())
        });
        on_cleanup(move || resize.remove());
        this
    }
    pub fn concentration(self) {
        self.focus.update(|v| *v = !*v);
        self.reveal.set(None);
    }
    pub fn focused(self) -> bool {
        self.focus.get()
    }
    fn narrow_window() -> bool {
        web_sys::window()
            .and_then(|w| w.inner_width().ok()?.as_f64())
            .is_some_and(|w| w <= 1000.)
    }
    fn compact(self) -> bool {
        self.preferences.get_untracked().compact || self.narrow.get_untracked()
    }
    fn visible(self, right: bool, canvas: bool) -> bool {
        if self.preferences.with(|p| p.compact) || self.narrow.get() {
            self.reveal.get() == Some(right)
        } else {
            !self.closed(right) && (right || !canvas || !self.canvas_focus.get())
        }
    }
    fn closed(self, right: bool) -> bool {
        self.focus.get() || self.geometry.with(|g| if right { g.right } else { g.left })
    }
    fn save(self) {
        let key = self.key.get_untracked();
        if !key.is_empty() && self.preferences.get_untracked().remember {
            self.layout_error
                .set(!write(&key, &self.geometry.get_untracked()));
        }
    }
    fn toggle(self, right: bool) {
        if self.compact() {
            self.reveal
                .update(|v| *v = if *v == Some(right) { None } else { Some(right) });
        } else {
            self.focus.set(false);
            self.geometry.update(|g| {
                if right {
                    g.right = !g.right
                } else {
                    g.left = !g.left
                }
            });
            self.save();
        }
    }
    fn width(self, right: bool) -> i32 {
        self.geometry.with_untracked(|g| {
            if right {
                g.right_width.unwrap_or(266)
            } else {
                g.left_width.unwrap_or(226)
            }
        })
    }
    fn resize(self, right: bool, width: i32) {
        self.geometry.update(|g| {
            if right {
                g.right_width = Some(width.clamp(240, 300))
            } else {
                g.left_width = Some(width.clamp(200, 260))
            }
        });
    }
    pub fn reset(self) {
        self.preferences.set(Preferences::default());
        self.geometry.set(Geometry::default());
        self.focus.set(false);
        self.reveal.set(None);
        self.save();
    }
}
#[component]
fn Side(
    right: bool,
    canvas: bool,
    title: &'static str,
    #[prop(optional_no_strip)] heading: Option<Signal<&'static str>>,
    children: Children,
) -> impl IntoView {
    let layout = expect_context::<Layout>();
    let drag = RwSignal::new(None::<(i32, i32, i32)>);
    let name = if right {
        "Toggle inspector"
    } else {
        "Toggle explorer"
    };
    let icon = if right { "panel-right" } else { "panel-left" };
    let direction = if right { -1 } else { 1 };
    let (min, max) = if right { (240, 300) } else { (200, 260) };
    let adjustable = move || {
        layout.visible(right, canvas)
            && !layout.preferences.with(|p| p.compact)
            && !layout.narrow.get()
    };
    view! {
        <aside class=if right {"side right"} else {"side left"}>
            <div class="side-head"><strong>{move||heading.map(|h|h.get()).unwrap_or(title)}</strong>
                <button class="flat icon" aria-label=name title=name
                    aria-expanded=move || layout.visible(right,canvas).to_string()
                    on:click=move |_| layout.toggle(right)><Icon name=icon/></button>
            </div>
            <div class="side-content">{children()}</div>
            <div class="resize" role="separator" aria-orientation="vertical"
                aria-label=if right {"Resize inspector"} else {"Resize explorer"}
                tabindex=move||if adjustable(){"0"}else{"-1"} aria-disabled=move||(!adjustable()).to_string()
                aria-valuemin=min.to_string() aria-valuemax=max.to_string()
                aria-valuenow=move||{layout.geometry.track();layout.width(right).clamp(min,max).to_string()}
                on:keydown=move |e: web_sys::KeyboardEvent| {
                    if !adjustable() {return; }
                    let step = match e.key().as_str() {"ArrowRight"=>10,"ArrowLeft"=>-10,_=>return};
                    e.prevent_default();
                    layout.resize(right,layout.width(right)+direction*step);layout.save();
                }
                on:pointerdown=move |e: web_sys::PointerEvent| {
                    if e.button()!=0 || !e.is_primary() || !adjustable() {return;}
                    if let Some(el)=e.current_target().and_then(|t|t.dyn_into::<Element>().ok()) {
                        if el.set_pointer_capture(e.pointer_id()).is_ok() {drag.set(Some((e.pointer_id(),e.client_x(),layout.width(right))));}
                    }
                }
                on:pointermove=move |e: web_sys::PointerEvent| {
                    if let Some((id,x,w))=drag.get_untracked() {if id==e.pointer_id() && adjustable(){layout.resize(right,w+direction*(e.client_x()-x));}}
                }
                on:lostpointercapture=move |_| {drag.set(None);layout.save();}
                on:pointerup=move |_| {drag.set(None);layout.save();}
                on:pointercancel=move |_| {drag.set(None);layout.save();}
            ></div>
        </aside>
    }
}

#[component]
pub(crate) fn Frame(
    left_title: &'static str,
    right_title: &'static str,
    #[prop(optional_no_strip)] left_heading: Option<Signal<&'static str>>,
    #[prop(optional_no_strip)] right_heading: Option<Signal<&'static str>>,
    left: Children,
    right: Children,
    children: Children,
) -> impl IntoView {
    let layout = expect_context::<Layout>();
    let is_canvas = left_title == "Maps";
    view! {
        <div class="workbench" class:left-closed=move || layout.closed(false) || (left_title=="Maps" && layout.canvas_focus.get())
             class:right-closed=move || layout.closed(true)
             class:reveal-left=move || layout.reveal.get()==Some(false)
             class:reveal-right=move || layout.reveal.get()==Some(true)
             style=move || layout.geometry.with(|g| {
                let mut s=String::new();
                if let Some(w)=g.left_width { s.push_str(&format!("--left-width:{}px;",w.clamp(200,260))); }
                if let Some(w)=g.right_width { s.push_str(&format!("--right-width:{}px;",w.clamp(240,300))); }
                s
             })>
            <Side right=false canvas=is_canvas title=left_title heading=left_heading>{left()}</Side>
            <main class="main">{children()}</main>
            <Side right=true canvas=false title=right_title heading=right_heading>{right()}</Side>
        </div>
    }
}
