//! Leptos Atlas vector mode. Only native receipts can install a document.
use super::*;
use loreforge_core::atlas::{
    dist, measure,
    vector::{
        self as v, path, scene, Art, Child, Command as Cmd, Contour, Geometry, Ink, Item, Knot,
        MapV2, Paint, Request, Semantic, Sheet, View as Reply,
    },
    Raster, Shape,
};
use serde_json::json;
use std::collections::BTreeMap;
mod dock;
mod recovery;
mod render;
mod tools;
use dock::Dock;
use render::Board;
#[derive(Clone)]
struct Document {
    parent: Option<String>,
    raw: String,
    doc: MapV2,
    view: Reply,
}
#[derive(Clone, Copy)]
pub(super) struct State {
    saved: RwSignal<Option<Arc<Document>>>,
    preview: RwSignal<Option<Arc<Document>>>,
    selection: RwSignal<Vec<String>>,
    focus: RwSignal<bool>,
    tool: RwSignal<String>,
    knots: RwSignal<Vec<Knot>>,
    undone: RwSignal<Vec<Knot>>,
    drag: RwSignal<Option<tools::Drag>>,
    space: RwSignal<bool>,
    snap: RwSignal<bool>,
    grid: RwSignal<f64>,
    name: RwSignal<String>,
    ink: RwSignal<Ink>,
    query: RwSignal<String>,
    labels: RwSignal<bool>,
    message: RwSignal<String>,
    offer: RwSignal<Option<v::SketchData>>,
}
impl State {
    pub(super) fn preview_pending(self) -> bool {
        self.preview.with(Option::is_some)
    }
    pub(super) fn can_date(self) -> bool {
        (self.knots.with(Vec::is_empty) || self.pencil_drag()) && self.preview.with(Option::is_none)
    }
    fn pencil_drag(self) -> bool {
        self.tool.with(|t| t == "Pencil") && self.drag.with(|g| g.is_some_and(|g| !g.pan))
    }
    pub(super) fn new() -> Self {
        Self {
            saved: RwSignal::new(None),
            preview: RwSignal::new(None),
            selection: RwSignal::new(vec![]),
            focus: RwSignal::new(false),
            tool: RwSignal::new("Select".into()),
            knots: RwSignal::new(vec![]),
            undone: RwSignal::new(vec![]),
            drag: RwSignal::new(None),
            space: RwSignal::new(false),
            snap: RwSignal::new(true),
            grid: RwSignal::new(0.),
            name: RwSignal::new("Study".into()),
            ink: RwSignal::new(Ink::default()),
            query: RwSignal::new(String::new()),
            labels: RwSignal::new(true),
            message: RwSignal::new(String::new()),
            offer: RwSignal::new(None),
        }
    }
    fn active(self) -> Option<Arc<Document>> {
        self.preview.get().or_else(|| self.saved.get())
    }
    pub(super) fn id(self) -> Option<String> {
        self.saved.with(|m| m.as_ref().map(|d| d.doc.id.clone()))
    }
    pub(super) fn palette_features(self, era: &str, query: &str) -> Vec<(AtlasTarget, String)> {
        self.saved.with(|saved| {
            let Some(document) = saved.as_ref() else {
                return Vec::new();
            };
            let Ok(sheet) = document.doc.sheet(era) else {
                return Vec::new();
            };
            sheet
                .items
                .iter()
                .filter(|(_, item)| {
                    item.semantic.is_some() && item.name.to_lowercase().contains(query)
                })
                .take(6)
                .map(|(id, item)| {
                    (
                        AtlasTarget::Feature {
                            map: document.doc.id.clone(),
                            era: era.to_owned(),
                            feature: id.clone(),
                        },
                        item.name.clone(),
                    )
                })
                .collect()
        })
    }

    fn can_step(self, redo: bool) -> bool {
        if self.drag.with(Option::is_some) {
            return false;
        }
        if redo && self.undone.with(|points| !points.is_empty()) {
            return true;
        }
        if self.knots.with(|points| !points.is_empty()) {
            return !redo;
        }
        self.saved.with(|doc| {
            doc.as_ref()
                .is_some_and(|d| if redo { d.view.redo } else { d.view.undo })
        })
    }
    // A sketch is a local branch until Finish succeeds. Keep complete knots
    // (including both handles), never snapshots of the document per click.
    fn step_point(self, redo: bool) -> bool {
        let (from, to) = if redo {
            (self.undone, self.knots)
        } else {
            (self.knots, self.undone)
        };
        if from.with_untracked(Vec::is_empty) {
            return false;
        }
        if let Some(Some(k)) = from.try_update(Vec::pop) {
            to.update(|ks| ks.push(k));
            self.message.set(String::new());
            return true;
        }
        false
    }
    fn cancel(self) {
        self.drag.set(None);
        self.space.set(false);
        self.preview.set(None);
        self.knots.set(vec![]);
        self.undone.set(vec![]);
    }
    pub(super) fn clear(self) {
        self.cancel();
        self.saved.set(None);
        self.offer.set(None);
        self.selection.set(vec![]);
        self.focus.set(false);
        self.query.set(String::new());
        self.message.set(String::new());
        self.tool.set("Select".into());
        self.ink.set(Ink::default());
        self.name.set("Study".into());
    }
    fn select(self, ids: Vec<String>, a: AtlasState) {
        a.selected.set(ids.first().cloned().unwrap_or_default());
        if let Some(d) = self.active() {
            if let Ok(e) = d.doc.sheet(&a.era.get_untracked()) {
                if let Some(i) = ids.first().and_then(|id| e.items.get(id)) {
                    self.name.set(i.name.clone());
                    if let Some(s) = &i.style {
                        self.ink.set(e.styles[s].clone())
                    }
                }
            }
        }
        self.selection.set(ids)
    }
    fn mode(self, tool: &str) {
        if !self.knots.with_untracked(Vec::is_empty) && !confirm("Discard the unfinished path?") {
            return;
        }
        self.drag.set(None);
        self.knots.set(vec![]);
        self.undone.set(vec![]);
        self.tool.set(tool.into());
        self.message.set(String::new())
    }
}
impl AtlasState {
    pub(super) fn is_vector(self, id: &str) -> bool {
        self.maps
            .with_untracked(|m| m.iter().any(|m| m.id == id && m.vector))
    }
    pub(super) async fn vector_open(
        self,
        map: String,
        era: String,
        item: String,
    ) -> Result<String, String> {
        let msg = self.send_vector(Request::Open { map }).await?;
        let d = self.vector.saved.get_untracked().ok_or("No vector map")?;
        if !era.is_empty() {
            self.choose_era(&d.doc.sheet(&era)?.id)
        }
        if !item.is_empty() {
            let e = d.doc.sheet(&self.era.get_untracked())?;
            let b = scene::bounds(e, e.items.get(&item).ok_or("Missing linked item")?);
            self.camera
                .update(|c| c.center([(b[0] + b[2]) * 0.5, (b[1] + b[3]) * 0.5], d.doc.extent));
            self.vector.select(vec![item], self)
        }
        self.editor.chronology_active.set(false);
        self.editor.atlas_active.set(true);
        Ok(msg)
    }
    fn choose_era(self, id: &str) {
        self.vector.cancel();
        self.vector.select(vec![], self);
        self.era.set(id.into());
        if let Some(d) = self.vector.saved.get_untracked() {
            if let Ok(e) = d.doc.sheet(id) {
                self.filter_layer.set(e.roots.last().unwrap().clone())
            }
        }
    }
    async fn send_vector(self, request: Request) -> Result<String, String> {
        let preview = matches!(request, Request::Plan { .. });
        let full = matches!(
            request,
            Request::Open { .. }
                | Request::New { .. }
                | Request::Upgrade { .. }
                | Request::Practice
        ) || matches!(&request,Request::History{action_kind,..} if action_kind=="copy");
        let drawing = match &request {
            Request::Edit { command, .. } => {
                matches!(command.as_ref(), Cmd::Create { .. })
                    || matches!(command.as_ref(), Cmd::Path { .. })
                        && !self.vector.knots.with_untracked(Vec::is_empty)
            }
            _ => false,
        };
        let reply = self
            .editor
            .call("atlas_vector", json!({"request":request}))
            .await?;
        let message = self.install(reply, full, preview).await?;
        if drawing {
            self.vector.tool.set("Select".into());
        }
        Ok(message)
    }
    async fn install(self, mut view: Reply, full: bool, preview: bool) -> Result<String, String> {
        let v = self.vector;
        // A proposal is private. Its preview needs typed geometry only, never
        // a second JSON buffer. For apply and history, patch the saved cache.
        if let Some(delta) = view.vertex.as_ref().filter(|_| !full) {
            let msg = view.notice.clone();
            let patch = |doc: &mut MapV2| -> Result<(), String> {
                let p = doc
                    .eras
                    .iter_mut()
                    .find(|e| e.id == delta.era)
                    .and_then(|e| e.vertices.get_mut(&delta.id))
                    .ok_or("Missing vertex. Reopen map.")?;
                if *p != delta.before || doc.id != view.map {
                    return Err("Stale vertex. Reopen map.".into());
                }
                *p = delta.after;
                Ok(())
            };
            if preview {
                let prior = v.saved.get_untracked().ok_or("Reopen map")?;
                let mut doc = prior.doc.clone();
                patch(&mut doc)?;
                v.preview.set(Some(Arc::new(Document {
                    parent: Some(prior.view.token.clone()),
                    raw: String::new(),
                    doc,
                    view,
                })));
            } else {
                let preview_key = v.preview.with_untracked(|p| {
                    p.as_ref()
                        .filter(|p| p.view.vertex == view.vertex)
                        .map(|p| p.view.token.clone())
                });
                v.saved
                    .try_update(|saved| -> Result<(), String> {
                        let d = Arc::make_mut(saved.as_mut().ok_or("Reopen map")?);
                        let mut change = view.change.clone();
                        // Validate the splice range before mutating either representation.
                        if d.raw
                            .get(
                                change.start
                                    ..change.start.checked_add(change.removed).ok_or("Overflow")?,
                            )
                            .is_none()
                            || d.raw.len() - change.removed + change.text.len() > v::LIMIT
                        {
                            return Err("Reopen map".into());
                        }
                        patch(&mut d.doc)?;
                        change.apply(&mut d.raw)?;
                        change.text.clear();
                        d.parent = Some(preview_key.unwrap_or_else(|| d.view.token.clone()));
                        d.view = view.clone();
                        d.view.change = change;
                        Ok(())
                    })
                    .ok_or("Editor closed")??;
                v.cancel();
                v.message.set(msg.clone());
            }
            return Ok(msg);
        }
        let mut raw = if full {
            String::new()
        } else {
            v.saved
                .get_untracked()
                .ok_or("Reopen vector map")?
                .raw
                .clone()
        };
        view.change.apply(&mut raw)?;
        view.change.text = String::new();
        let doc: MapV2 = serde_json::from_str(&raw).map_err(|e| format!("Reload map: {e}"))?;
        if doc.id != view.map {
            return Err("Map identity changed".into());
        }
        let msg = view.notice.clone();
        if preview {
            v.preview.set(Some(Arc::new(Document {
                parent: None,
                raw,
                doc,
                view,
            })));
            return Ok(msg);
        }
        if full {
            v.clear();
            self.open.set(None);
            self.sketch.set(None);
            self.camera.update(|c| c.fit(doc.extent));
            self.era.set(doc.eras[0].id.clone());
            self.filter_layer.set(String::new())
        }
        let era = self.era.get_untracked();
        let e = doc.sheet(&era).unwrap_or(&doc.eras[0]);
        self.era.set(e.id.clone());
        if !e.layers.contains_key(&self.filter_layer.get_untracked()) {
            self.filter_layer.set(e.roots.last().unwrap().clone())
        }
        let ids = if view.created.is_empty() {
            v.selection
                .get_untracked()
                .into_iter()
                .filter(|k| e.items.contains_key(k))
                .collect()
        } else {
            view.created.iter().take(4096).cloned().collect()
        };
        let refresh = full || !view.dirty;
        v.cancel();
        v.saved.set(Some(Arc::new(Document {
            parent: None,
            raw,
            doc,
            view,
        })));
        v.select(ids, self);
        v.message.set(msg.clone());
        if refresh {
            self.list().await?
        }
        Ok(msg)
    }
    fn invoke_vector(self, r: Request) {
        if self.historical() || self.editor.busy.get_untracked() {
            return;
        }
        self.editor.run(async move {
            let reply = self.send_vector(r).await;
            if let Err(e) = &reply {
                self.vector.message.set(e.clone())
            }
            reply
        })
    }
    fn command(self, cmd: Cmd) {
        let v = self.vector;
        if !v.knots.with_untracked(Vec::is_empty)
            && !matches!(
                cmd,
                Cmd::Create { .. } | Cmd::Path { .. } | Cmd::Subdivide { .. }
            )
        {
            v.message
                .set("Finish or cancel the current sketch before editing objects.".into());
            return;
        }
        if v.preview.get_untracked().is_some() || v.offer.get_untracked().is_some() {
            return;
        }
        if let Some(d) = v.saved.get_untracked() {
            let map = d.view.map.clone();
            let expected = d.view.token.clone();
            let era = self.era.get_untracked();
            let review = matches!(
                &cmd,
                Cmd::Promote { .. }
                    | Cmd::Remove { .. }
                    | Cmd::Transform { .. }
                    | Cmd::Boolean { .. }
                    | Cmd::Subdivide { .. }
                    | Cmd::MoveVertex { .. }
                    | Cmd::EraseVertex { .. }
                    | Cmd::SplitEdge { .. }
                    | Cmd::Style { shared: true, .. }
            );
            let command = Box::new(cmd);
            self.invoke_vector(if review {
                Request::Plan {
                    map,
                    expected,
                    era,
                    command,
                }
            } else {
                Request::Edit {
                    map,
                    expected,
                    era,
                    command,
                }
            })
        }
    }
    fn history_vector(self, action: &str) {
        let v = self.vector;
        if self.editor.busy.get_untracked()
            || self.historical()
            || v.drag.with_untracked(Option::is_some)
            || v.preview.with_untracked(Option::is_some)
            || v.offer.with_untracked(Option::is_some)
        {
            return;
        }
        if matches!(action, "undo" | "redo") {
            let redo = action == "redo";
            if !v.can_step(redo) || v.step_point(redo) {
                return;
            }
        }
        if action == "discard" && !confirm("Discard the entire applied draft and its undo history?")
        {
            return;
        }
        if !self.vector.knots.with_untracked(Vec::is_empty) {
            self.vector
                .message
                .set("Finish or cancel this sketch first".into());
            return;
        }
        if let Some(d) = self.vector.saved.get_untracked() {
            self.invoke_vector(Request::History {
                map: d.view.map.clone(),
                expected: d.view.token.clone(),
                action_kind: action.into(),
            })
        }
    }
    fn exchange(self, kind: &'static str) {
        let Some(d) = self.vector.saved.get_untracked() else {
            return;
        };
        if self.historical() || self.vector.preview.get_untracked().is_some() {
            return;
        }
        if kind=="export"&&!confirm("Export all visible layers at 1 px per unit, ignoring search? Authored text is public. Hidden objects, automatic labels, article IDs, properties and history stay in Atlas. Choose a new .svg file."){return}
        self.editor.run(async move{
 let args=json!({"kind":kind,"map":d.view.map,"expected":d.view.token,"era":self.era.get_untracked()});
 let r:Option<Reply>=self.editor.call("atlas_vector_file",args).await.inspect_err(|e|{self.vector.message.set(e.clone());})?;
 let Some(r)=r else{return Ok(String::new())};
 if kind=="export"{self.vector.message.set(r.notice.clone());return Ok(r.notice)}
 self.install(r,false,true).await
 })
    }
}
fn confirm(s: &str) -> bool {
    window().confirm_with_message(s).unwrap_or(false)
}
#[component]
pub(super) fn Launch(
    state: AtlasState,
    title: RwSignal<String>,
    vector_launch: RwSignal<bool>,
) -> impl IntoView {
    let w = RwSignal::new(2048);
    let h = RwSignal::new(1536);
    let locked = move || state.editor.locked() || state.historical();
    view! {
    <div class="lf-vector-launch">
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-controls="vector-create" aria-expanded=move||vector_launch.get().to_string()
        on:click=move|_|vector_launch.update(|open|*open = !*open)>"Vector maps"</button>
    <div id="vector-create" hidden=move||!vector_launch.get()>
    <label>"Width" <input class:lf-control=true data-surface="well" type="number" min="1" prop:value=move||w.get() on:input=move|e|w.set(event_target_value(&e).parse().unwrap_or(0))/></label>
    <label>"Height" <input class:lf-control=true data-surface="well" type="number" min="1" prop:value=move||h.get() on:input=move|e|h.set(event_target_value(&e).parse().unwrap_or(0))/></label>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" disabled=locked on:click=move|_|{let mut name=title.get_untracked();if name.trim().is_empty(){name="Untitled map".into()}state.invoke_vector(Request::New{title:name,extent:Raster{width:w.get_untracked(),height:h.get_untracked()}})}>"New vector map"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=locked on:click=move|_|state.invoke_vector(Request::Practice)>"Practice · Canal districts"</button>
    <Show when=move||state.open.with(Option::is_some)>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||locked()||state.open.with(|o|o.as_ref().is_none_or(|m|m.dirty)) on:click=move|_|{
    if let Some(m)=state.map(){
    let path=state.editor.workspace.with_untracked(|w|w.path.clone());
    let check=window().local_storage().ok().flatten().is_some_and(|s|m.map.eras.iter().all(|e|matches!(s.get_item(&format!("loreforge-atlas-sketch/v1/{path}/{}/{}",m.map.id,e.id)),Ok(None))));
    if !check{state.editor.message.set("Resolve all era sketches before upgrading.".into());return}
    if confirm("Back up v1 locally and replace this map with v2? Older apps cannot open it. Save or commit a separate backup first."){state.invoke_vector(Request::Upgrade{map:m.map.id.clone(),expected:m.token.clone()})}
    }
    }>"Upgrade this saved map…"</button>
    </Show></div></div>
    }
}
#[component]
pub(super) fn Studio(state: AtlasState, inspector_open: RwSignal<bool>) -> impl IntoView {
    let toggle = expect_context::<crate::panels::InspectorToggle>();
    let tools_open = expect_context::<crate::panels::Panels>().drawing;
    let a = state;
    let v = a.vector;
    let blocked = move || {
        a.editor.busy.get()
            || a.historical()
            || v.preview.with(Option::is_some)
            || v.offer.with(Option::is_some)
    };
    Effect::new(move |_| {
        if a.historical() && v.knots.with_untracked(Vec::is_empty) {
            v.cancel();
            v.tool.set("Select".into())
        }
    });
    // A disabled or disappearing toolbar button returns focus to body.
    // Keep history reachable there without stealing native input shortcuts.
    let history = window_event_listener(leptos::ev::keydown, move |ev| {
        use wasm_bindgen::JsCast;
        if a.editor.atlas_active.get_untracked()
            && (ev.ctrl_key() || ev.meta_key())
            && matches!(ev.key().to_lowercase().as_str(), "z" | "y")
            && ev
                .target()
                .and_then(|t| t.dyn_into::<web_sys::Element>().ok())
                .is_some_and(|el| el.tag_name() == "BODY")
        {
            tools::shortcut(a, ev);
        }
    });
    let blur = window_event_listener(leptos::ev::blur, move |_| v.abort_drag());
    on_cleanup(move || {
        history.remove();
        blur.remove();
    });
    view! {
    <section class="vector-studio" class:vector-focus=move||v.focus.get()
        on:keydown=move|ev:web_sys::KeyboardEvent|{
            use wasm_bindgen::JsCast;
            if (ev.ctrl_key() || ev.meta_key()) && matches!(ev.key().to_lowercase().as_str(), "z"|"y")
                && ev.target().and_then(|t|t.dyn_into::<web_sys::Element>().ok())
                    .is_some_and(|el|el.closest("input, textarea, select, [contenteditable], canvas").ok().flatten().is_none()) {
                tools::shortcut(a,ev);
            }
        }>
    <div class="vector-row">
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|v.focus.update(|x|*x = !*x)>{move||if v.focus.get(){"Exit focus"}else{"Focus canvas"}}</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-pressed=move || inspector_open.get().to_string()
        on:click=move |_| toggle.0.run(())>"Vector inspector"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || a.historical() aria-controls="lf-drawing" aria-expanded=move || tools_open.get().to_string()
        on:click=move |_| tools_open.update(|open| *open = !*open)>{move || if tools_open.get() {"Hide drawing tools"} else {"Drawing tools"}}</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || tools_open.get() || a.historical() popovertarget="lf-quick-draw"
        aria-label="Quick drawing tools">{move || v.tool.get()}" ▾"</button>
    <Show when=move || !tools_open.get() && !a.historical()>
    <div id="lf-quick-draw" popover="auto" class="lf-quick" role="group" aria-label="Drawing modes">
        {tools::TOOLS.into_iter().map(|t|view!{
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=blocked aria-pressed=move||(v.tool.get()==t).to_string()
                on:click=move|_|v.mode(t)>{t}</button>
        }).collect_view()}
    </div>
    </Show>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Zoom out" on:click=move|_|a.zoom_vector(0.8,None)>"−"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.zoom_vector(0.,None)>"Fit"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Zoom in" on:click=move|_|a.zoom_vector(1.25,None)>"+"</button>
    <select class:lf-control=true data-surface="well" aria-label="Vector era" disabled=move||a.editor.busy.get()||v.preview.with(Option::is_some)||a.editor.sketch_at_risk.get() on:change=move|ev|a.choose_era(&event_target_value(&ev))>
    {move||v.saved.get().map(|d|d.doc.eras.iter().map(|e|view!{<option value=e.id.clone() prop:selected=e.id==a.era.get()>{e.name.clone()}</option>}).collect_view())}
    </select>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||blocked()||!v.can_step(false) on:click=move|_|a.history_vector("undo")>"Undo"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||blocked()||!v.can_step(true) on:click=move|_|a.history_vector("redo")>"Redo"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" disabled=move||blocked()||!v.knots.with(Vec::is_empty)||v.drag.with(Option::is_some) on:click=move|_|a.history_vector("save")>"Save Atlas"</button>
    <strong>{move||v.saved.with(|d|d.as_ref().map(|d|if d.view.conflict{"Conflict · save a copy"}else if d.view.dirty{"Local draft"}else{"Saved"}))}</strong>
    </div>
    <recovery::Restore a/>
    <div id="lf-drawing" class="vector-row lf-vector-tools lf-material-group" role="group" aria-label="Drawing tools" data-density="compact" data-surface="well" hidden=move||a.historical() || !tools_open.get()>
    {tools::TOOLS.into_iter().enumerate().map(|(i,t)|view!{<crate::material::Action name=crate::material::Name::new(format!("lf-draw-{i}"),t) surface=crate::material::Surface::Flat intent=crate::material::Intent::Normal state=crate::material::ButtonState {disabled:Some(Signal::derive(blocked)),pressed:Some(Signal::derive(move||v.tool.get()==t)),..Default::default()} activate=Callback::new(move|()|v.mode(t))/>}).collect_view()}
    </div>
    <div class="vector-row" hidden=move||v.knots.with(Vec::is_empty)||v.pencil_drag()||v.preview.with(Option::is_some)>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=blocked on:click=move|_|a.finish(false,false)>"Finish"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=blocked on:click=move|_|a.finish(true,false)>"Close path"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=blocked on:click=move|_|a.finish(true,true)>"Add island or hole"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||blocked()||!v.can_step(false) on:click=move|_|a.history_vector("undo")>"Back one point"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=blocked on:click=move|_|v.cancel()>"Cancel sketch"</button>
    </div>
    <div class="vector-row" hidden=move||v.preview.with(Option::is_none)>
    <strong>{move||v.preview.get().map(|d|d.view.notice.clone())}</strong>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" disabled=move||a.editor.busy.get() on:click=move|_|if let Some(d)=v.preview.get_untracked(){a.invoke_vector(Request::Apply{receipt:d.view.token.clone()})}>"Apply preview"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||a.editor.busy.get() on:click=move|_|v.preview.set(None)>"Cancel preview"</button>
    </div>
    <small hidden=move||a.historical()||v.preview.with(Option::is_some)>{move||match v.tool.get().as_str(){
        "Select" if v.selection.with(Vec::is_empty)=>"Click an object or its outline. Alt-click cycles overlaps. Shift-click adds to the selection.",
        "Select"=>"Drag to move. Use Nodes to edit points or open Vector inspector to scale, rotate or delete.",
        "Nodes"|"Insert"|"Erase node"=>"Select a path, then drag a node or handle, insert on an edge or erase a point.",
        "Pen"|"Polygon"|"Bézier"|"Cut"=>"Click to add points. Undo and Redo edit the sketch. Enter finishes it.",
        _=>"V selects objects. Escape cancels a gesture."
    }}</small>
    <div class="vector-main">
    <Board a/>
    <crate::panels::Divider navigator=false/>
    <aside hidden=move||!inspector_open.get() aria-label="Vector inspector"><Dock a/></aside>
    </div>
    <div role="status">{move||format!("{} · {} selected · {:.0}% · {}",if a.historical(){"Inspect date".into()}else{v.tool.get()},v.selection.with(Vec::len),a.camera.get().zoom*100.,v.message.get())}</div>
    </section>
    }
}
