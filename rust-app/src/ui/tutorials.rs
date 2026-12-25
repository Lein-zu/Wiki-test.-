use leptos::prelude::*;
use serde::Serialize;

use super::Editor;
use crate::{atlas_ui::AtlasState, chronology_ui::ChronologyState};

const WELCOME_SEEN: &str = "loreforge.tutorial-welcome.v1";
const TOPICS: &[(&str, &[&str])] = &[
    (
        "Workspaces",
        &[
            "To start a world, create an empty folder (in the folder chooser or your file manager), then open it with Choose workspace. Default workspace opens the app-managed folder.",
            "Loreforge remembers your regular workspace. Use Refresh disk after making changes from a text editor. Save or discard active drafts before switching.",
            "Open the sample workspace to practice. Its edits stay in its own folder. Return to my workspace switches back to the folder you were using.",
        ],
    ),
    (
        "Writing articles",
        &[
            "In Wiki, choose New article. Give it a unique slug like river-notes, then write a Markdown heading and a few lines. The preview updates while you type.",
            "Save before closing the app. Unsaved Wiki text is kept in memory only. Search for a phrase from the article. Use the tag and property filters to organize related entries. Use Rename / move article to change a slug while keeping existing internal links resolvable.",
        ],
    ),
    (
        "Links and backlinks",
        &[
            "In the sample, open Start Here and follow The Sere Basin. Hover a blue link for a preview. Open Fenward and look for Backlinks to find articles that point to it.",
            "In a practice article, type [[Fen to find suggestions, or use [[Fenward|western ferry town]] for a custom label. After saving, click a missing title to start a draft. A missing stable ID needs the original article restored. For an ambiguous title, choose a specific article with autocomplete.",
        ],
    ),
    (
        "Tags and properties",
        &[
            "In Wiki, open Tags & filters. Select geography/settlements and search for ferry. Tag filters include descendants and combine with the search field.",
            "Open Fenward and expand Article metadata. Its Population is a number, Ferry landing is a boolean and Map position points to an Atlas marker. Try sorting by Population in Tags & filters.",
            "Use Manage tags to create a colored practice tag such as geography/river-towns. Assign it using autocomplete, or select article rows and apply it under Bulk edit. Article metadata also lets you apply or save a property template.",
        ],
    ),
    (
        "Atlas and measurements",
        &[
            "Open Atlas and choose Sere Basin overview. Drag to pan and scroll to zoom. Switch between After the accord and Before the accord to compare the border.",
            "Select Mire Ferry to see its route length in reed-miles. Select Reed Compact to see a territory with a hole and a scaled area. Use Measure distance to draw a separate measurement.",
            "On the practice map, clear any historical date, choose New marker, click a location, name it and Apply feature. Try Undo and Redo, then Save atlas. Import PNG opens your own static PNG as a new basemap.",
        ],
    ),
    (
        "Timeline and calendars",
        &[
            "Open Timeline. Survey Season and Accord Talks overlap. The Lantern Vigil has a bounded estimate and the undated Old Weir Register appears in Unplaced events. Use Tracks or the canon filter to find the Dry Channel alternative.",
            "Select Glassbreak, then Inspect event date and open its Atlas target. View Opening of the New Lock at a later date to see how the active features change. Clear the inspection date to edit the Atlas again.",
            "In the date calculator, convert charter/founding/0/7/0 to bell. Both calendars use the basin axis. They count different day lengths and the Bell epoch is basin@360.",
            "Choose New calendar and review the JSON fields. Set a unique ID and define the axis, anchor, ticks per day and year rules. Calendars on the same axis need an explicit shared tick unit and anchor. Apply record, then Save chronology.",
        ],
    ),
    (
        "Git sync and recovery",
        &[
            "Use a separate private GitHub lore repository. Clone it with system Git, set up your credential helper or SSH agent, then open the clone with Choose workspace. The practice copy has Git controls disabled.",
            "Save each module, commit from its tab, then Pull. Review your commits and verify the destination is private before enabling Push. A diverged branch needs reconciliation in Git.",
            "If an article save conflicts, keep the draft under a new slug. Show revisions can load a Git version as a draft. Atlas and Timeline can reopen applied recovery drafts. Save a recovery copy of a conflicted map, or copy the Timeline recovery JSON before discarding its draft.",
        ],
    ),
    ("Drawing a vector map", &[
      "In the sample workspace, choose Atlas, then Vector maps and Practice · Canal districts. This creates a new practice map. To draw from scratch, choose New vector map instead.",
      "Find object lists both provinces. Choose West, then Nodes. Drag a shared corner and inspect both banks before applying the preview. Undo returns both shapes to their previous positions.",
      "Choose Pen, click along a proposed road and Finish. Choose Make Atlas feature with category road, review the preview and apply. Enter fenward in Article slug and bind it. Save Atlas before setting validity and linking events in Timeline.",
      "Try Polygon and Close path, then draw a smaller ring inside the selected drawing and choose Add island or hole. Promote it as a region to see its area. Ctrl+S saves changes. Applied edits recover locally.",
    ]),
];

#[derive(Serialize)]
struct SampleRequest {
    reset: bool,
}

fn welcome_storage() -> Option<web_sys::Storage> {
    web_sys::window()?.local_storage().ok().flatten()
}

pub(super) fn first_visit() -> bool {
    welcome_storage()
        .and_then(|s| s.get_item(WELCOME_SEEN).ok().flatten())
        .is_none()
}
const INTRO: [(&str,&str,&str,&str);4]=[
    ("Choose a workspace","Make a world of your own.","Keep the history, geography and manuscripts of a world together in a local workspace.","workspace"),
    ("Write an article","Write your first manuscript.","Create an article, connect places and people through internal links, and find references in the inspector.","wiki"),
    ("Explore the atlas","Give your world geography.","Explore the atlas, select a settlement and experiment with editable territories in the vector studio.","atlas"),
    ("Build a chronology","Place events in time.","Browse the chronology and custom calendar. Build a history that belongs to your world.","timeline"),
];

pub(super) fn open_sample(editor: Editor, reset: bool) {
    if editor.locked() {
        return;
    }
    editor.run(async move {
        let workspace = editor
            .call("sample_workspace", SampleRequest { reset })
            .await?;
        editor.set_workspace(workspace);
        editor.auxiliary.set("");
        editor.atlas_active.set(false);
        editor.chronology_active.set(false);
        editor.list().await?;
        if editor
            .catalog
            .with_untracked(|items| items.iter().any(|item| item.id == "start-here"))
        {
            editor.open_now("start-here".into()).await?;
        }
        Ok(if reset {
            "Opened a fresh sample. The previous copy remains on disk."
        } else {
            "Opened the Sere Basin sample workspace."
        }
        .into())
    });
}

#[component]
pub(super) fn TutorialControls(
    editor: Editor,
    atlas: AtlasState,
    chronology: ChronologyState,
) -> impl IntoView {
    let welcome = RwSignal::new(
        welcome_storage()
            .and_then(|storage| storage.get_item(WELCOME_SEEN).ok().flatten())
            .is_none(),
    );
    let open = RwSignal::new(true);
    let step = RwSignal::new(0usize);
    const LAST_TOPIC: &str = "loreforge.tutorial-topic.v1";
    let resume = welcome_storage()
        .and_then(|s| s.get_item(LAST_TOPIC).ok().flatten())
        .and_then(|s| s.parse::<usize>().ok())
        .filter(|n| *n < TOPICS.len())
        .unwrap_or_default();
    let topic = RwSignal::new(resume);
    Effect::new(move |_| {
        let current = topic.get();
        if let Some(storage) = welcome_storage() {
            let _ = storage.set_item(LAST_TOPIC, &current.to_string());
        }
    });
    let confirm_reset = RwSignal::new(false);
    let dismiss_welcome = move || {
        welcome.set(false);
        if let Some(storage) = welcome_storage() {
            let _ = storage.set_item(WELCOME_SEEN, "seen");
        }
    };
    let choose_context = move || {
        if editor.atlas_active.get_untracked() {
            topic.set(4);
        } else if editor.chronology_active.get_untracked() {
            topic.set(5);
        }
    };

    view! {
        <crate::presentation::Frame left_title="Walkthrough" right_title="Practice guide"
            left=Box::new(move||view!{
                <Show when=move||welcome.get()>
                    <div class="section"><span class="eyebrow">"Getting started"</span><div class="tree">{INTRO.iter().enumerate().map(|(i,(label,_,_,icon))|{let glyph=match *icon{"workspace"=>"folder","wiki"=>"book","atlas"=>"map",_=>"timeline"};view!{<button class:active=move||step.get()==i on:click=move |_|step.set(i)><crate::presentation::Icon name=glyph/>{*label}</button>}}).collect_view()}</div></div>
                </Show>
                <div class="tree" hidden=move||welcome.get()>{TOPICS.iter().enumerate().map(|(i,(title,_))|view!{<button class:active=move||topic.get()==i on:click=move |_|{dismiss_welcome();open.set(true);topic.set(i);}>{*title}</button>}).collect_view()}</div>}.into_any())
            right=Box::new(move||view!{
                <Show when=move||welcome.get()><div class="section stack"><span class="eyebrow">"Your first steps"</span>{["Open a world","Create a manuscript","Inspect a place","Select an event"].into_iter().enumerate().map(|(i,label)|view!{<div class="row"><span class="step-circle" class:complete=move||{step.get()>i}>{i+1}</span><span>{label}</span></div>}).collect_view()}</div></Show>
                <div class="section stack"><span class="eyebrow">"Sample world"</span><p class="hint">"Exercises use fictional Sere Basin data in a separate workspace. Your own files are preserved."</p></div>}.into_any())>
            <div class="module-toolbar"><span class="crumb">"Onboarding / "<b>"Practice world"</b></span><div class="spacer"></div>
                <button class="flat" hidden=move||!welcome.get() on:click=move |_|{dismiss_welcome();editor.auxiliary.set("");}><crate::presentation::Icon name="arrow"/>"Skip onboarding"</button></div>
            <div class="stage onboarding-stage"><section class="tutorials welcome-paper paper" aria-label="Loreforge tutorials">
            <div class="onboard-art"><img src="assets/mark.svg" alt=""/><div class="mini-book"><span>"SERE"</span><span>"WORLD ATLAS"</span></div><div class="mini-map"><img src="assets/basin-map.svg" alt="Sere Basin map"/></div><div class="mini-compass"><crate::presentation::kit::Compass/></div></div>
            <Show when=move||welcome.get()>
                <div class="eyebrow">{move||format!("Step {} of 4",step.get()+1)}</div>
                <h1>{move||INTRO[step.get()].1}</h1><p>{move||INTRO[step.get()].2}</p>
                <div class="onboard-progress">{(0..4).map(|i|view!{<button aria-label=format!("Step {}",i+1) class:active=move||step.get()==i on:click=move |_|step.set(i)></button>}).collect_view()}</div>
                <div class="row wrap">
                    <button class="reverse" disabled=move||step.get()==0 on:click=move |_|step.update(|i|*i=i.saturating_sub(1))><crate::presentation::Icon name="chevron"/>"Back"</button>
                    <button class="primary" on:click=move |_|if step.get_untracked()==3{dismiss_welcome()}else{step.update(|i|*i+=1)}><crate::presentation::Icon name="arrow"/>{move||if step.get()==3{"Finish"}else{"Continue"}}</button>
                    <button class="flat" disabled=move||editor.locked() on:click=move |_|{
                        dismiss_welcome();
                        match step.get_untracked(){0=>editor.auxiliary.set("Workspace"),1=>{editor.auxiliary.set("");editor.atlas_active.set(false);editor.chronology_active.set(false);},2=>atlas.enter(),_=>chronology.enter(None)}
                    }><crate::presentation::Icon name="compass"/>{move||format!("Try in {}",match step.get(){0=>"Workspace",1=>"Wiki",2=>"Atlas",_=>"Timeline"})}</button>
                </div>
            </Show>
            <div class="tutorial-detail" hidden=move||welcome.get()>
            <div class="eyebrow">{move||format!("Topic {} of {}",topic.get()+1,TOPICS.len())}</div>
            <h1>{move||TOPICS[topic.get()].0}</h1>
            <div class="controls">
                <button aria-controls="tutorial-content" aria-expanded=move || open.get().to_string()
                    on:click=move |_| {
                        dismiss_welcome();
                        confirm_reset.set(false);
                        if !open.get_untracked() {
                            choose_context();
                        }
                        open.update(|value| *value = !*value);
                    }>"Tutorials"</button>

            </div>
            <div id="tutorial-content" hidden=move || !open.get()>
                <div class="controls">
                    <label for="tutorial-topic">"Topic"</label>
                    <select id="tutorial-topic" prop:value=move || topic.get().to_string()
                        on:change=move |event| {
                            if let Ok(index) = event_target_value(&event).parse::<usize>() {
                                if index < TOPICS.len() {
                                    topic.set(index);
                                }
                            }
                        }>
                        {TOPICS.iter().enumerate().map(|(index, (title, _))| {
                            view! { <option value=index.to_string() selected=move || topic.get()==index>{*title}</option> }
                        }).collect_view()}
                    </select>
                    <button disabled=move || topic.get() == 0
                        on:click=move |_| topic.update(|index| *index = index.saturating_sub(1))>"Previous topic"</button>
                    <button disabled=move || topic.get() + 1 == TOPICS.len()
                        on:click=move |_| topic.update(|index| *index = (*index + 1).min(TOPICS.len() - 1))>"Next topic"</button>
                    <button on:click=move |_| topic.set(0)>"Restart tutorial"</button>
                </div>
                <ol aria-live="polite">
                    {move || TOPICS[topic.get()].1.iter().map(|step| view! { <li>{*step}</li> }).collect_view()}
                </ol>
                <div class="controls">
                    <button hidden=move || topic.get() == 0 || topic.get() == 6
                        disabled=move || editor.locked()
                        on:click=move |_| match topic.get_untracked() {
                            4 => atlas.enter(),
                            5 => chronology.enter(None),
                            _ => {
                                editor.auxiliary.set("");
                                editor.atlas_active.set(false);
                                editor.chronology_active.set(false);
                            }
                        }>{move || match topic.get() {
                            4 => "Go to Atlas",
                            5 => "Go to Timeline",
                            _ => "Go to Wiki",
                        }}</button>
                    <button disabled=move || editor.locked() || editor.workspace.with(|w| w.generation == 0 || w.is_sample)
                        on:click=move |_| open_sample(editor, false)>"Open sample workspace"</button>
                    <button disabled=move || editor.locked() || editor.workspace.with(|w| w.generation == 0)
                        on:click=move |_| confirm_reset.update(|value| *value = !*value)>"Reset sample workspace…"</button>
                </div>
                <Show when=move || confirm_reset.get()>
                    <p>"Open a fresh copy of the Sere Basin? Your current practice copy will remain on disk."</p>
                    <div class="controls">
                        <button disabled=move || editor.locked() on:click=move |_| {
                            confirm_reset.set(false);
                            open_sample(editor, true);
                        }>"Open fresh copy"</button>
                        <button on:click=move |_| confirm_reset.set(false)>"Cancel reset"</button>
                    </div>
                </Show>
            </div>
            </div>
        </section></div>
        </crate::presentation::Frame>
    }
}
