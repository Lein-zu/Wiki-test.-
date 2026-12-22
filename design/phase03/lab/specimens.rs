use crate::kit::*;
use leptos::prelude::*;

#[component]
pub fn Explorer() -> impl IntoView {
    view! {
        <Section title="Visual system"><div class="tree">
            <Action label="Materials" icon="layers" class="flat active" action="lab-scroll:0" current=true/>
            <Action label="Controls" icon="settings" class="flat" action="lab-scroll:1"/>
            <Action label="Interaction states" icon="cursor" class="flat" action="lab-scroll:2"/>
            <Action label="Popovers & motion" icon="more" class="flat" action="lab-scroll:3"/>
            <Action label="Instruments" icon="compass" class="flat" action="lab-scroll:4"/>
        </div></Section>
        <Section title="Review"><p class="hint">"Use the live controls and the preview-state selector in the status bar. This is the approval reference, not a production migration."</p></Section>
    }
}

#[component]
pub fn Inspector() -> impl IntoView {
    view! {
        <Section title="Lighting"><div class="light-diagram"><span>"LIGHT ↘"</span><div class="raised"></div></div>
            <p class="hint">"Consistent top-left highlight; shadows fall to the lower right. Depth is reserved for actual affordances."</p>
        </Section>
        <Section title="Depth tokens">
            { [("−1","Recessed"),("0","Base"),("1","Work surface"),("2","Raised"),("3","Floating")].into_iter()
                .map(|(label,value)|view!{ <Property label=label value=value/> }).collect_view() }
        </Section>
        <Section title="Typography">
            <div class="editor-font" style="font-size:24px">"Aa"</div><div class="hint">"Georgia · 17 px reading"</div>
            <div style="font-size:18px;margin-top:8px">"Aa"</div><div class="hint">"Segoe UI · 13 px controls"</div>
        </Section>
        <Section title="Motion">
            <Property label="Push-back" value="120 ms"/><Property label="Panels" value="240 ms"/><Property label="Popover" value="190 ms"/>
        </Section>
    }
}

#[component]
fn Materials() -> impl IntoView {
    use Material::*;
    let colors=[("Surface","#F2EBF3"),("Paper","#FCFAF7"),("Title","#FAF8FB"),("Panel","#E8DFEB"),("Light","#FFFFFF"),("Shadow","#D5C8D8"),("Accent","#7D5BA6"),("Deep","#5C3B85"),("Text","#2E2A32"),("Fog green","#DEE7DF"),("Sage","#829B89"),("Deep green","#486454")];
    view! {
        <section class="lab-block" id="lab-0"><h2>"Materials & color"</h2>
            <div class="swatches">{colors.into_iter().map(|(name,color)|view!{
                <div class="swatch"><span style=format!("background:{color}")></span><b>{name}</b><small>{color}</small></div>
            }).collect_view()}</div>
            <div class="material-grid">{[(Base,"Base",0),(Paper,"Paper",1),(Raised,"Raised",2),(Recessed,"Recessed",-1),(Floating,"Floating",3),(Metal,"Metal",2),(Sage,"Sage panel",1)]
                .into_iter().map(|(kind,label,level)| view!{
                    <Surface kind=kind class="material-sample"><b>{label}</b><small>"Level "{level}</small></Surface>
                }).collect_view()}</div>
        </section>
    }
}

#[component]
fn Controls() -> impl IntoView {
    let snap=RwSignal::new(true);
    let grid=RwSignal::new(false);
    let raw = RwSignal::new(String::new());
    let status = RwSignal::new(String::from("Confirmed"));
    let range = RwSignal::new(String::from("63"));
    let saved = RwSignal::new(String::from("63"));
    let editing=RwSignal::new(false);
    view! {
        <section class="lab-block" id="lab-1"><h2>"Controls"</h2><div class="lab-controls">
            <div><span class="eyebrow">"Actions"</span><div class="row wrap">
                <Action label="Save" icon="save" action="lab-demo" class="primary"/>
                <Action label="New article" icon="plus" action="lab-demo"/>
                <Action label="More" icon="more" action="lab-menu" icon_only=true/>
                <Action label="Disabled" icon="lock" action="lab-demo" disabled=true/>
            </div></div>
            <div><span class="eyebrow">"Inputs & selectors"</span>
                <div class="row wrap" style="margin:8px 0"><Field label="Sample input" placeholder="Search manuscripts" input=Callback::new(move |s|raw.set(s))/>
                    <Selector label="Sample select" options=(&["Confirmed","Draft"] as &[&str]) change=Callback::new(move |s|status.set(s))/></div>
                <div class="row wrap">
                    <Switch label="Snap nodes" checked=snap.into() change=Callback::new(move |v| snap.set(v))/>
                    <Switch label="Grid" checked=grid.into() change=Callback::new(move |v| grid.set(v))/>
                    <input type="checkbox" checked=true aria-label="Sample checkbox"/>
                </div>
            </div>
            <div><span class="eyebrow">"Tabs & sliders"</span><div class="segmented">
                <Segment label="Read" icon="book" selected=Signal::derive(move || !editing.get()) choose=Callback::new(move |_|editing.set(false))/>
                <Segment label="Edit" icon="edit" selected=editing.into() choose=Callback::new(move |_|editing.set(true))/>
            </div><Slider label="Sample range" initial=63 preview=Callback::new(move |v|range.set(v)) commit=Callback::new(move |v|saved.set(v))/></div>
            <div><span class="eyebrow">"Tree & status"</span><div class="tree">
                <Action label="Geography" icon="folder" action="lab-demo" class="flat"/>
                <Action label="Sere Basin" icon="file" action="lab-demo" class="flat active nested" current=true/>
            </div><div class="row"><Badge label="Canon" green=true/><Badge label="Draft"/><span class="dot"></span>" Saved"</div></div>
        </div></section>
    }
}

#[component]
fn States() -> impl IntoView {
    view! {
        <section class="lab-block" id="lab-2"><h2>"Interaction states"</h2><div class="state-matrix">
        {["Normal","Hover","Pressed","Selected","Focus-visible","Disabled"].into_iter().enumerate().map(|(i,n)|view!{
            <div><small>{n}</small>
                <Action label=" Control" action="lab-demo" icon="edit" class=["","demo-hover","is-pressed","active","demo-focus",""][i] disabled=(i==5)/>
                <input aria-label=format!("{n} field") value="Field" class=match i {4=>"demo-focus",1=>"demo-hover",_=>""} disabled=(i==5)/>
            </div>
        }).collect_view()}
        </div></section>
    }
}

#[component]
fn Instruments() -> impl IntoView {
    let open=RwSignal::new(false);
    view! {
        <section class="lab-block" id="lab-3"><h2>"Popovers & motion"</h2><div class="row wrap">
            <Action label="Menu" icon="more" action="lab-menu"/>
            <Action label="Dialog" icon="window" action="lab-dialog"/>
            <Action label="Command palette" icon="search" action="command"/>
            <button class="hold" data-action="hold-alt" id="hold-btn">"Hold to confirm"<div class="hold-ring"></div></button>
        </div><p class="hint">"Press and hold, or activate with Enter / Space for an accessible alternative."</p>
        <div class="gooey-tray" id="gooey" class:open=move || open.get()>
            <button class="icon primary" data-action="gooey" title="Expand quick tools" aria-label="Expand quick tools" aria-expanded=move || open.get().to_string() on:click=move |_|open.update(|v|*v=!*v)><Icon name="plus"/></button>
            <Action label="Quick edit" icon="edit" action="lab-demo" class="gooey-child" icon_only=true/>
            <Action label="Quick pin" icon="pin" action="lab-demo" class="gooey-child" icon_only=true/>
            <Action label="Quick event" icon="clock" action="lab-demo" class="gooey-child" icon_only=true/>
        </div><div class="row wrap"><Badge label="Opaque fallback"/><span class="hint">"No Mica or refractive renderer is implemented here."</span></div></section>
        <section class="lab-block" id="lab-4"><h2>"Cartographic instruments"</h2><div class="instrument-samples">
            <Compass/><Ruler marks=(&["0","10","20","30"] as &[&str])/>
            <div class="vector-instrument recessed">
                <Action label="Select" icon="cursor" action="lab-demo" class="active" icon_only=true/>
                <Action label="Nodes" icon="nodes" action="lab-demo" icon_only=true/>
                <Action label="Measure" icon="ruler" action="lab-demo" icon_only=true/>
            </div>
        </div></section>
    }
}

#[component]
pub fn Sheet() -> impl IntoView {
    view! {
        <Toolbar tools=Box::new(||view!{
            <Action label="Return to Wiki" icon="book" action="go-wiki"/>
            <Action label="Commands" icon="search" action="command"/>
        }.into_any())>"Design lab / "<b>"Material & component system"</b></Toolbar>
        <div class="stage lab-stage"><div class="lab-sheet">
            <div class="archive-head"><div class="eyebrow">"Loreforge · Design system 2.0"</div><h1>"Material laboratory"</h1><p>"Touch, depth and editorial clarity."</p></div>
            <Materials/><Controls/><States/><Instruments/>
        </div></div>
    }
}

#[component]
pub fn Preview(state: String) -> impl IntoView {
    let (label,icon,title,description,button,mark,action)=match state.as_str(){
        "loading"=>("Loading","clock","Loading Design lab…","Simulated loading state for visual review.","Show content","check","restore"),
        "error"=>("Error","alert","Unable to load Design lab","The sample data could not be opened. Your local files remain unchanged.","Retry","rotate","restore"),
        _=>("Empty","layers","No sample selected","Restore the visual component examples.","Restore samples","plus","empty-action:restore")
    };
    view!{
        <Toolbar tools=Box::new(||().into_any())>"Design lab / "<b>{label}</b></Toolbar>
        <div class="stage"><div class="state-view"><div class="state-card" class:error=(label=="Error")>
            <div class="state-icon"><Icon name=icon/></div><h2>{title}</h2>
            {(label=="Loading").then(||view!{<div class="skeleton"></div><div class="skeleton short"></div>})}
            <p>{description}</p><Action label=button icon=mark action=action class=if label=="Loading"{""}else{"primary"}/>
        </div></div></div>
    }
}
