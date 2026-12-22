//! Presentation only. Semantic data-action events bubble to one host adapter.
use leptos::prelude::*;

include!("icons.rs");

#[component]
pub fn Icon(name: &'static str) -> impl IntoView {
    view! { <svg class="ic" aria-hidden="true" viewBox="0 0 24 24" inner_html=glyph(name)></svg> }
}

#[component]
pub fn Action(
    label: &'static str,
    action: &'static str,
    #[prop(optional)] icon: &'static str,
    #[prop(optional)] class: &'static str,
    #[prop(optional)] icon_only: bool,
    #[prop(optional)] disabled: bool,
    #[prop(optional)] current: bool,
) -> impl IntoView {
    let name = icon_only.then_some(label);
    view! {
        <button class=class class:icon=icon_only data-action=action disabled=disabled
            aria-label=name title=name aria-current=current.then_some("true")>
            {(!icon.is_empty()).then(|| view!{<Icon name=icon/>})}
            {(!icon_only).then_some(label)}
        </button>
    }
}

#[component]
pub fn Section(title: &'static str, children: Children) -> impl IntoView {
    view! { <div class="section"><div class="section-heading"><span class="eyebrow">{title}</span></div>{children()}</div> }
}

#[component]
pub fn Property(label: &'static str, value: &'static str) -> impl IntoView {
    view! { <div class="property-line"><span>{label}</span><b>{value}</b></div> }
}

#[component]
pub fn Switch(label: &'static str, checked: Signal<bool>, change: Callback<bool>) -> impl IntoView {
    view! { <label class="switch">
        <input type="checkbox" data-setting="" prop:checked=move || checked.get()
            on:change=move |e| change.run(event_target_checked(&e))/>
        <span class="track"></span><span>{label}</span>
    </label> }
}

#[component]
pub fn Badge(label: &'static str, #[prop(optional)] green: bool) -> impl IntoView {
    view! { <span class="badge" class:green=green>{label}</span> }
}

#[derive(Clone, Copy)]
pub enum Material { Base, Paper, Raised, Recessed, Floating, Metal, Panel, Sage, Engraved }

impl Material {
    pub fn class(self) -> &'static str {
        match self {
            Self::Base => "material-base", Self::Paper => "material-paper",
            Self::Raised => "material-raised", Self::Recessed => "material-recessed",
            Self::Floating => "material-float", Self::Metal => "material-metal",
            Self::Sage => "material-sage", Self::Panel => "material-panel", Self::Engraved => "material-engraved",
        }
    }
}

#[component]
pub fn Surface(kind: Material, #[prop(optional)] class: &'static str, children: Children) -> impl IntoView {
    view! { <div class=format!("{class} {}",kind.class())>{children()}</div> }
}

#[component]
pub fn Compass() -> impl IntoView {
    view! { <div class="compass metal" aria-label="Compass: north up" inner_html=COMPASS></div> }
}

#[component]
pub fn Toolbar(children: Children, tools: Children) -> impl IntoView {
    view! { <div class="module-toolbar"><span class="crumb">{children()}</span><div class="spacer"></div>{tools()}</div> }
}

#[component]
pub fn Panel(side: &'static str, title: &'static str, name: &'static str, children: Children) -> impl IntoView {
    let icon = if side=="left" {"panel-left"} else {"panel-right"};
    view! {
        <aside class=format!("side {side}") id=side>
            <div class="side-head"><strong id=format!("{side}-title")>{title}</strong>
                <button class="flat icon" data-action=side aria-label=format!("Toggle {name}") aria-expanded="true" title=format!("Collapse {side} panel")><Icon name=icon/></button>
            </div>
            <div class="side-content" id=format!("{side}-content")>{children()}</div>
            <div class="resize" data-resize=side role="separator" aria-orientation="vertical" aria-label=format!("Resize {name}") tabindex="0"></div>
        </aside>
    }
}

#[component]
pub fn Workbench(left: Children, right: Children, children: Children) -> impl IntoView {
    view! { <div class="workbench" id="workbench">{left()}<main id="main" class="main">{children()}</main>{right()}</div> }
}

#[component]
pub fn Dialog(title: &'static str, close_label: &'static str, children: Children) -> impl IntoView {
    view! { <div class="scrim"><section class="dialog" role="dialog" aria-modal="true" aria-label=title>
        <header><h2>{title}</h2><Action icon="x" label=close_label action="close" icon_only=true class="flat"/></header>{children()}
    </section></div> }
}

/// Native editing remains in the input. The owner receives the raw value.
#[component]
pub fn Field(label: &'static str, placeholder: &'static str, input: Callback<String>) -> impl IntoView {
    view! { <input placeholder=placeholder aria-label=label on:input=move |e| input.run(event_target_value(&e))/> }
}

#[component]
pub fn Selector(label: &'static str, options: &'static [&'static str], change: Callback<String>) -> impl IntoView {
    view! { <select aria-label=label on:change=move |e| change.run(event_target_value(&e))>
        {options.iter().copied().map(|name| view!{<option>{name}</option>}).collect_view()}
    </select> }
}

#[component]
pub fn Slider(label: &'static str, initial: u8, preview: Callback<String>, commit: Callback<String>) -> impl IntoView {
    view! { <input type="range" aria-label=label value=initial
        on:input=move |e|preview.run(event_target_value(&e))
        on:change=move |e|commit.run(event_target_value(&e))/> }
}

#[component]
pub fn Segment(label: &'static str, icon: &'static str, selected: Signal<bool>, choose: Callback<()>) -> impl IntoView {
    view! { <button type="button" data-action="lab-seg" class:active=move || selected.get()
        aria-pressed=move || selected.get().to_string() on:click=move |_|choose.run(())><Icon name=icon/>{label}</button> }
}

#[component]
pub fn Ruler(marks: &'static [&'static str]) -> impl IntoView {
    view! { <div class="ruler horizontal metal">{marks.iter().copied().map(|m|view!{<span>{m}</span>}).collect_view()}</div> }
}
