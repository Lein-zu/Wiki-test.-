//! Compile-only CSR probe for the existing loreforge-ui package.
//! Copy to a temporary rust-app/examples/ directory with its policy module as
//! described in IMPLEMENTATION_PLAN.md. No backend or IPC is required.
#[path = "probe/meridian.rs"]
mod meridian;
use leptos::prelude::*;
use meridian::{Preferences, Task};

#[component]
fn PaneToggle(
    label: &'static str,
    target: &'static str,
    expanded: Signal<bool>,
    toggle: Callback<()>,
) -> impl IntoView {
    view! {
        <button
            type="button"
            aria-controls=target
            aria-expanded=move || expanded.get().to_string()
            on:click=move |_| toggle.run(())
        >{label}</button>
    }
}

#[component]
fn Probe() -> impl IntoView {
    let width = RwSignal::new(1366_u16);
    let wanted = RwSignal::new(true);
    let layout = Memo::new(move |_| {
        Preferences {
            nav: Some(222),
            inspector: wanted.get().then_some(264),
            focus: false,
        }
        .resolve(width.get(), Task::Canvas)
    });
    let docked = Signal::derive(move || layout.get().inspector > 0);
    let overlay = RwSignal::new(false);
    let expanded = Signal::derive(move || docked.get() || overlay.get());
    let toggle = Callback::new(move |_: ()| {
        if overlay.get_untracked() {
            overlay.set(false);
        } else if docked.get_untracked() {
            wanted.set(false);
        } else {
            wanted.set(true);
            overlay.set(!docked.get_untracked());
        }
    });
    view! {
        <label>
            "Test width"
            <input type="range" min="480" max="2560" value="1366"
                on:input=move |ev| {
                    if let Ok(w) = event_target_value(&ev).parse::<u16>() {
                        overlay.set(false);
                        width.set(w);
                    }
                }
            />
        </label>
        <PaneToggle label="Inspector" target="probe-inspector" expanded toggle/>
        <output>{move || format!("Center {} px", layout.get().center)}</output>
        <aside id="probe-inspector" hidden=move || !expanded.get()>
            {move || if docked.get() { "Docked" } else { "Temporary" }}
        </aside>
    }
}

fn main() {
    leptos::mount::mount_to_body(Probe);
}
