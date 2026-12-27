pub mod kit;
mod specimens;
use kit::*;
use leptos::prelude::*;
use specimens::*;

const MODULES: [(&str,&str,&str);8] = [
    ("wiki","Wiki","book"),("atlas","Atlas","map"),("vector","Vector","vector"),
    ("timeline","Timeline","timeline"),("calendar","Calendars","calendar"),
    ("workspace","Workspace","folder"),("settings","Settings","settings"),
    ("onboarding","Onboarding","compass")
];

#[component]
fn Chrome() -> impl IntoView {
    view! {
        <header class="titlebar">
            <div class="brand"><img src="assets/mark.svg" alt=""/><strong>"Loreforge"</strong><span class="title-divider"></span><span id="world-title">"Sere Basin"</span></div>
            <div class="title-center">"Sere Basin "<span>"—"</span>" Visual prototype"</div>
            <div class="window-controls">
                <Action class="flat" icon_only=true action="focus" label="Toggle concentration mode" icon="focus"/>
                <Action class="flat" icon_only=true action="window" label="Toggle compact window preview" icon="window"/>
            </div>
        </header>
        <div class="menubar">
            <div class="menus">{["File","Edit","View","Help"].into_iter().map(|name| view!{<button class="flat" data-menu=name>{name}</button>}).collect_view()}</div>
            <button class="command-key" data-action="command"><span data-icon="search"><Icon name="search"/></span>" Search, commands… "<kbd>"Ctrl K"</kbd></button>
            <button class="flat small" data-action="lab"><span data-icon="layers"><Icon name="layers"/></span>" Design lab"</button>
        </div>
        <nav class="modulebar" aria-label="Modules" id="modulebar">
            {MODULES.into_iter().map(|(id,label,icon)| view!{<button data-module=id class="" aria-current="false"><Icon name=icon/>{label}</button>}).collect_view()}
        </nav>
    }
}

#[component]
fn Status(preview: RwSignal<String>) -> impl IntoView {
    view! {
        <footer class="statusbar">
            <button class="flat path-status" data-module="workspace"><span data-icon="folder"><Icon name="folder"/></span>" "<span id="path">"Local / Sere Basin"</span></button>
            <span class="status-separator"></span><span class="save-status"><i></i><span id="save-status">"Demo · local"</span></span>
            <div class="spacer"></div><span id="context-status">"Design lab"</span><span class="status-separator"></span>
            <select aria-label="Preview state" id="preview-state" on:change=move |e| preview.set(event_target_value(&e))>
                <option value="normal">"Content"</option><option value="empty">"Empty"</option><option value="loading">"Loading"</option><option value="error">"Error"</option>
            </select>
            <Action class="flat" action="focus" label="Concentration mode" icon="focus" icon_only=true/>
        </footer>
    }
}

#[component]
fn Overlay(mode: String) -> impl IntoView {
    if mode=="command" {
        view!{ <Dialog title="Command palette" close_label="Close palette">
            <div class="search-box"><Icon name="search"/><input id="command-input" placeholder="Search commands or modules" aria-label="Search commands"/></div>
            <div class="command-list">
            {MODULES.into_iter().chain([("lab","Design lab","layers")]).map(|(id,label,icon)| view!{
                <button data-module=id><Icon name=icon/>{format!("Open {label}")}<div class="spacer"></div><Icon name="arrow"/></button>
            }).collect_view()}
            <Action label="Toggle concentration" icon="focus" action="focus"/>
            <Action label="New manuscript" icon="plus" action="new-article"/>
            </div>
        </Dialog> }.into_any()
    } else if mode=="lab-dialog" {
        view!{ <Dialog title="Example dialog" close_label="Close dialog">
            <p>"Save the sample material preferences?"</p><label>"Label"<input placeholder="Material name"/></label>
            <div class="row" style="justify-content:flex-end"><Action label="Cancel" action="close" class="flat"/><Action label="Confirm" action="confirm" icon="check" class="primary"/></div>
        </Dialog> }.into_any()
    } else {
        let items = match mode.as_str() {
            "lab-menu"=>vec![("Create article","plus","new-article"),("Open lab dialog","window","lab-dialog"),("Command palette","search","command")],
            "File"=>vec![("New manuscript","plus","new-article"),("Open workspace","folder","open-workspace"),("Save sample","save","demo-save")],
            "Edit"=>vec![("Undo","undo","vector-undo"),("Redo","redo","vector-redo")],
            "View"=>vec![("Toggle explorer","panel-left","left"),("Toggle inspector","panel-right","right"),("Concentration mode","focus","focus"),("Compact window","window","window"),("Material laboratory","layers","lab")],
            "Help"=>vec![("Walkthrough","compass","open-onboard"),("Command palette","search","command")],
            _=>return ().into_any(),
        };
        view!{ <div class="popover morph" role="menu">
            {items.into_iter().map(|(label,icon,action)|view!{<button role="menuitem" data-action=action><Icon name=icon/>{label}</button>}).collect_view()}
        </div> }.into_any()
    }
}

#[component]
fn Laboratory() -> impl IntoView {
    let preview=RwSignal::new("normal".to_string());
    let overlay=RwSignal::new(String::new());
    view! {
        <div id="app">
            <Chrome/>
            <Workbench
                left=Box::new(|| view!{ <Panel side="left" title="Laboratory" name="explorer"><Explorer/></Panel> }.into_any())
                right=Box::new(|| view!{ <Panel side="right" title="Material specification" name="inspector"><Inspector/></Panel> }.into_any())>
                {move || match preview.get().as_str() {
                    "normal"=>view!{<Sheet/>}.into_any(),
                    state=>view!{<Preview state=state.to_owned()/>}.into_any(),
                }}
            </Workbench>
            <Status preview=preview/>
        </div>
        <div id="overlay" on:input=move |ev: web_sys::Event| {
            if let Some(mode) = event_target::<web_sys::Element>(&ev).get_attribute("data-mode") {
                overlay.set(mode);
            }
        }>{move || view!{<Overlay mode=overlay.get()/>}}</div>
        <div id="toast" role="status" aria-live="polite"></div>
    }
}

fn main() {
    leptos::mount::mount_to_body(Laboratory);
}
