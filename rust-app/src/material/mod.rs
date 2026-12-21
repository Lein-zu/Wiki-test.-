//! Phase B controls. Adapters own document state and route commands.
use leptos::prelude::*;

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Surface {
    Flat,
    Raised,
    Well,
    Paper,
    Instrument,
    Floating,
}

impl Surface {
    pub fn name(self) -> &'static str {
        match self {
            Self::Flat => "flat",
            Self::Raised => "raised",
            Self::Well => "well",
            Self::Paper => "paper",
            Self::Instrument => "instrument",
            Self::Floating => "floating",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Density {
    Compact,
    Regular,
}

impl Density {
    fn name(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Regular => "regular",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Intent {
    Normal,
    Primary,
    Danger,
}

impl Intent {
    fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Primary => "primary",
            Self::Danger => "danger",
        }
    }
}

#[derive(Clone)]
pub struct Name {
    pub id: String,
    pub label: String,
    pub description: Option<String>,
}

impl Name {
    pub fn new(id: impl Into<String>, label: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            description: None,
        }
    }

    pub fn described_by(mut self, id: impl Into<String>) -> Self {
        self.description = Some(id.into());
        self
    }
}

#[derive(Clone, Copy, Default)]
pub struct ButtonState {
    pub disabled: Option<Signal<bool>>,
    pub busy: Option<Signal<bool>>,
    pub pressed: Option<Signal<bool>>,
    pub current: Option<Signal<bool>>,
    pub expanded: Option<Signal<bool>>,
}

impl ButtonState {
    fn blocked(self) -> bool {
        self.disabled.is_some_and(|value| value.get()) || self.busy.is_some_and(|value| value.get())
    }

    fn blocked_now(self) -> bool {
        self.disabled.is_some_and(|value| value.get_untracked())
            || self.busy.is_some_and(|value| value.get_untracked())
    }
}

#[derive(Clone, Copy)]
pub enum Icon {
    Add,
    Search,
    Close,
    Compass,
}

impl Icon {
    fn path(self) -> &'static str {
        match self {
            Self::Add => "M12 5v14M5 12h14",
            Self::Search => "M21 21l-5-5M18 10a8 8 0 1 1-16 0 8 8 0 0 1 16 0",
            Self::Close => "M6 6l12 12M18 6L6 18",
            Self::Compass => "M12 2a10 10 0 1 0 0 20 10 10 0 0 0 0-20M16 8l-2 6-6 2 2-6z",
        }
    }
}

/// Native activation is the sole source of actions. Submit uses the form owner.
#[component]
pub fn Action(
    name: Name,
    surface: Surface,
    intent: Intent,
    state: ButtonState,
    activate: Callback<()>,
    #[prop(optional)] icon: Option<Icon>,
    #[prop(optional)] icon_only: bool,
    #[prop(optional)] submit: bool,
    #[prop(optional)] controls: Option<String>,
    #[prop(optional)] node_ref: NodeRef<leptos::html::Button>,
) -> impl IntoView {
    let label = name.label.clone();
    view! {
        <button class="lf-control lf-action" id=name.id
            type=if submit { "submit" } else { "button" }
            data-surface=surface.name() data-intent=intent.name()
            class:lf-icon-only=icon_only
            aria-label=name.label aria-describedby=name.description
            aria-controls=controls node_ref=node_ref
            disabled=move || state.blocked()
            aria-busy=move || state.busy.map(|v| v.get().to_string())
            aria-pressed=move || state.pressed.map(|v| v.get().to_string())
            aria-current=move || state.current.map(|v| if v.get() {"page"} else {"false"})
            aria-expanded=move || state.expanded.map(|v| v.get().to_string())
            on:click=move |_| {
                if !submit && !state.blocked_now() {
                    activate.run(());
                }
            }>
            {icon.map(|glyph| view! {
                <svg class="lf-glyph" viewBox="0 0 24 24" aria-hidden="true" focusable="false">
                    <path d=glyph.path()/>
                </svg>
            })}
            <span class:lf-visually-hidden=icon_only>{label}</span>
            <span class="lf-busy-mark" aria-hidden="true"
                hidden=move || !state.busy.is_some_and(|v| v.get())>"…"</span>
        </button>
    }
}

/// Shared surface, with mounted children. Only adapters decide visibility.
#[component]
pub fn Group(
    name: Name,
    surface: Surface,
    density: Density,
    children: Children,
    #[prop(optional)] visible: Option<Signal<bool>>,
) -> impl IntoView {
    view! {
        <div class="lf-material-group" role="group" aria-label=name.label id=name.id
            aria-describedby=name.description data-surface=surface.name() data-density=density.name()
            hidden=move || visible.is_some_and(|v| !v.get())>
            {children()}
        </div>
    }
}

/// Text values remain raw. Commit/cancel, parsing and composition policy belong to the owner.
#[component]
pub fn TextField(
    name: Name,
    value: Signal<String>,
    change: Callback<String>,
    #[prop(optional)] search: bool,
    #[prop(optional)] required: bool,
    #[prop(optional)] readonly: bool,
    #[prop(optional)] disabled: Option<Signal<bool>>,
    #[prop(optional)] invalid: Option<Signal<bool>>,
    #[prop(optional)] node_ref: NodeRef<leptos::html::Input>,
    #[prop(optional)] form_name: Option<String>,
) -> impl IntoView {
    view! {
        <label class="lf-field">
            <span>{name.label}</span>
            <input class="lf-control" data-surface="well" id=name.id
                type=if search { "search" } else { "text" }
                name=form_name node_ref=node_ref required=required readonly=readonly
                prop:value=move || value.get()
                aria-describedby=name.description
                aria-invalid=move || invalid.map(|v| v.get().to_string())
                disabled=move || disabled.is_some_and(|v| v.get())
                on:input=move |ev| {
                    if !readonly && !disabled.is_some_and(|v| v.get_untracked()) {
                        change.run(event_target_value(&ev));
                    }
                }/>
        </label>
    }
}

#[component]
pub fn Manuscript(name: Name, value: Signal<String>, change: Callback<String>) -> impl IntoView {
    view! {
        <label class="lf-field">
            <span>{name.label}</span>
            <textarea class="lf-control lf-manuscript" data-surface="paper" id=name.id
                aria-describedby=name.description prop:value=move || value.get()
                on:input=move |ev| change.run(event_target_value(&ev))/>
        </label>
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ChoiceKind {
    Checkbox,
    Radio,
    Switch,
}

#[component]
pub fn Choice(
    name: Name,
    kind: ChoiceKind,
    checked: Signal<bool>,
    change: Callback<bool>,
    #[prop(optional)] group: Option<String>,
    #[prop(optional)] value: Option<String>,
    #[prop(optional)] disabled: Option<Signal<bool>>,
) -> impl IntoView {
    view! {
        <label class="lf-choice">
            <input class="lf-control" id=name.id
                type=if kind == ChoiceKind::Radio { "radio" } else { "checkbox" }
                role=(kind == ChoiceKind::Switch).then_some("switch")
                name=group value=value prop:checked=move || checked.get()
                aria-describedby=name.description disabled=move || disabled.is_some_and(|v| v.get())
                on:change=move |ev| {
                    if !disabled.is_some_and(|v| v.get_untracked()) {
                        change.run(event_target_checked(&ev));
                    }
                }/>
            <span>{name.label}</span>
        </label>
    }
}

/// Keyed options are supplied by the owner. No per-option effect or click listener.
#[component]
pub fn SelectField(
    name: Name,
    value: Signal<String>,
    options: Vec<(String, String)>,
    change: Callback<String>,
    #[prop(optional)] disabled: Option<Signal<bool>>,
) -> impl IntoView {
    view! {
        <label class="lf-field">
            <span>{name.label}</span>
            <select class="lf-control" data-surface="well" id=name.id
                aria-describedby=name.description disabled=move || disabled.is_some_and(|v| v.get())
                prop:value=move || value.get()
                on:change=move |ev| {
                    if !disabled.is_some_and(|v| v.get_untracked()) {
                        change.run(event_target_value(&ev));
                    }
                }>
                {options.into_iter().map(|(key,label)| {
                    let selected = key.clone();
                    view! { <option value=key selected=move || value.with(|v| v == &selected)>{label}</option> }
                }).collect_view()}
            </select>
        </label>
    }
}

#[derive(Clone, Copy)]
pub struct RangeSpec {
    pub min: i32,
    pub max: i32,
    pub step: u32,
    pub unit: &'static str,
}

#[component]
pub fn Slider(
    name: Name,
    range: RangeSpec,
    value: Signal<i32>,
    preview: Callback<i32>,
    commit: Callback<i32>,
    #[prop(optional)] disabled: Option<Signal<bool>>,
) -> impl IntoView {
    let parse = move |raw: String| {
        raw.parse::<i32>()
            .ok()
            .filter(|v| *v >= range.min && *v <= range.max && range.step > 0)
    };
    let id = name.id.clone();
    view! {
        <div class="lf-range">
            <label for=id.clone()>{name.label}</label>
            <output for=id.clone()>{move || format!("{} {}", value.get(), range.unit)}</output>
            <input class="lf-control" type="range" id=id min=range.min max=range.max step=range.step
                aria-describedby=name.description disabled=move || disabled.is_some_and(|v| v.get())
                prop:value=move || value.get().to_string()
                on:input=move |ev| {
                    if !disabled.is_some_and(|v| v.get_untracked()) {
                        if let Some(next) = parse(event_target_value(&ev)) { preview.run(next); }
                    }
                }
                on:change=move |ev| {
                    if !disabled.is_some_and(|v| v.get_untracked()) {
                        if let Some(next) = parse(event_target_value(&ev)) { commit.run(next); }
                    }
                }/>
        </div>
    }
}

#[component]
pub fn Disclosure(
    name: Name,
    open: Signal<bool>,
    toggle: Callback<bool>,
    children: Children,
) -> impl IntoView {
    let content = format!("{}-content", name.id);
    view! {
        <div class="lf-disclosure">
            <Action name=name surface=Surface::Flat intent=Intent::Normal
                state=ButtonState { expanded: Some(open), ..Default::default() }
                controls=content.clone() activate=Callback::new(move |()| toggle.run(!open.get_untracked()))/>
            <div id=content hidden=move || !open.get()>{children()}</div>
        </div>
    }
}

#[component]
pub fn ScrollRegion(name: Name, children: Children) -> impl IntoView {
    view! {
        <div class="lf-scroll" role="region" tabindex="0" aria-label=name.label
            id=name.id aria-describedby=name.description>{children()}</div>
    }
}

#[derive(Clone, Copy)]
pub enum Severity {
    Normal,
    Success,
    Warning,
    Error,
}

impl Severity {
    fn name(self) -> &'static str {
        match self {
            Self::Normal => "normal",
            Self::Success => "success",
            Self::Warning => "warning",
            Self::Error => "error",
        }
    }
}

#[component]
pub fn Feedback(
    name: Name,
    severity: Severity,
    message: Signal<String>,
    #[prop(optional)] urgent: bool,
) -> impl IntoView {
    view! {
        <div class="lf-feedback" id=name.id data-severity=severity.name()
            role=if urgent {"alert"} else {"status"} aria-label=name.label
            aria-describedby=name.description>{move || message.get()}</div>
    }
}

/// A controlled, mounted surface. The overlay owner controls opening, origin,
/// dismissal and focus isolation; this primitive never installs global events.
#[component]
pub fn FloatingSurface(
    name: Name,
    visible: Signal<bool>,
    glass: bool,
    children: Children,
) -> impl IntoView {
    view! {
        <section class="lf-floating" role="group" id=name.id aria-label=name.label
            aria-describedby=name.description data-surface=Surface::Floating.name() data-glass=glass.to_string()
            hidden=move || !visible.get()>{children()}</section>
    }
}

/// Browser-owned nonmodal top layer. The owner supplies a docked fallback if
/// the target WebView does not support native popovers.
#[component]
pub fn QuickPopover(
    name: Name,
    children: Children,
    #[prop(optional)] glass: bool,
) -> impl IntoView {
    let panel = format!("{}-panel", name.id);
    let label = name.label.clone();
    view! {
        <button class="lf-control lf-action" data-surface="raised" type="button" id=name.id
            aria-describedby=name.description popovertarget=panel.clone() aria-controls=panel.clone()>
            {name.label}
        </button>
        <div class="lf-floating lf-quick-surface" id=panel popover="auto"
            role="group" aria-label=label data-surface=Surface::Floating.name() data-glass=glass.to_string()>
            {children()}
        </div>
    }
}

#[component]
pub fn Modal(name: Name, children: Children) -> impl IntoView {
    let dialog = NodeRef::<leptos::html::Dialog>::new();
    let panel = format!("{}-dialog", name.id);
    let label = name.label.clone();
    view! {
        <button class="lf-control lf-action" data-surface="raised" type="button"
            id=name.id aria-haspopup="dialog" aria-controls=panel.clone() aria-describedby=name.description
            on:click=move |_| {
                if let Some(node) = dialog.get_untracked() { let _ = node.show_modal(); }
            }>{name.label}</button>
        <dialog node_ref=dialog id=panel class="lf-floating lf-dialog" data-surface=Surface::Floating.name()
            aria-label=label>
            {children()}
            <form method="dialog"><button class="lf-control lf-action" type="submit"
                data-surface="raised" autofocus=true>"Close dialog"</button></form>
        </dialog>
    }
}
