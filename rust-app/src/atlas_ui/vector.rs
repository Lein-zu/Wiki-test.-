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
    dock: RwSignal<bool>,
    tool: RwSignal<String>,
    knots: RwSignal<Vec<Knot>>,
    undone: RwSignal<Vec<Knot>>,
    ready: RwSignal<bool>,
    session: RwSignal<u32>,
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
            dock: RwSignal::new(true),
            tool: RwSignal::new("Select".into()),
            knots: RwSignal::new(vec![]),
            undone: RwSignal::new(vec![]),
            ready: RwSignal::new(false),
            session: RwSignal::new(0),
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
        self.ready.set(false);
        self.session.update(|n| *n = n.wrapping_add(1));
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
        self.editor.auxiliary.set("");
        self.editor.vector_requested.set(true);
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
            self.editor.vector_requested.set(true);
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
        if !v.ready.get_untracked()
            || v.preview.get_untracked().is_some()
            || v.offer.get_untracked().is_some()
        {
            return;
        }
        if let Some(d) = v.saved.get_untracked() {
            let map = d.view.map.clone();
            let expected = d.view.token.clone();
            let era = self.era.get_untracked();
            // Decorative objects have independent geometry. A regular move,
            // rotation or scale is one undoable edit, not a topology proposal.
            let review = match &cmd {
                Cmd::Transform { items, .. } => !d.doc.sheet(&era).is_ok_and(|sheet| {
                    !items.is_empty()
                        && items.iter().all(|id| {
                            sheet.items.get(id).is_some_and(|item| {
                                matches!(&item.geometry, Geometry::Art(_))
                                    && item.semantic.is_none()
                            })
                        })
                }),
                _ => matches!(
                    &cmd,
                    Cmd::Promote { .. }
                        | Cmd::Remove { .. }
                        | Cmd::Boolean { .. }
                        | Cmd::Subdivide { .. }
                        | Cmd::MoveVertex { .. }
                        | Cmd::EraseVertex { .. }
                        | Cmd::SplitEdge { .. }
                        | Cmd::Style { shared: true, .. }
                ),
            };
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
    fn can_delete_vector(self) -> bool {
        let v = self.vector;
        !self.editor.locked()
            && !self.historical()
            && v.ready.get()
            && v.preview.with(Option::is_none)
            && v.offer.with(Option::is_none)
            && v.drag.with(Option::is_none)
            && v.knots.with(Vec::is_empty)
            && v.saved.with(|doc| {
                doc.as_ref()
                    .is_some_and(|d| !d.view.dirty && !d.view.conflict)
            })
    }
    fn delete_vector(self) {
        if !self.can_delete_vector() {
            return;
        }
        let Some(d) = self.vector.saved.get_untracked() else {
            return;
        };
        self.editor.run(async move {
            self.editor
                .call::<()>(
                    "atlas_delete",
                    Expected {
                        id: &d.view.map,
                        expected: &d.view.token,
                    },
                )
                .await?;
            self.vector.clear();
            self.selected.set(String::new());
            self.list().await?;
            Ok("Deleted vector map. Other maps and raster assets were kept.".into())
        });
    }
    fn history_vector(self, action: &str) {
        let v = self.vector;
        if !v.ready.get_untracked()
            || self.editor.busy.get_untracked()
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
pub(super) fn Launch(state: AtlasState, title: RwSignal<String>) -> impl IntoView {
    let w = RwSignal::new(2048);
    let h = RwSignal::new(1536);
    let locked = move || state.editor.locked() || state.historical();
    view! {
    <details><summary>"Vector maps"</summary>
    <label>"Vector map name" <input prop:value=move||title.get() maxlength="100" on:input=move|e|title.set(event_target_value(&e))/></label>
    <label>"Width" <input type="number" min="1" prop:value=move||w.get() on:input=move|e|w.set(event_target_value(&e).parse().unwrap_or(0))/></label>
    <label>"Height" <input type="number" min="1" prop:value=move||h.get() on:input=move|e|h.set(event_target_value(&e).parse().unwrap_or(0))/></label>
    <button disabled=locked on:click=move|_|{let mut name=title.get_untracked();if name.trim().is_empty(){name="Untitled map".into()}state.invoke_vector(Request::New{title:name,extent:Raster{width:w.get_untracked(),height:h.get_untracked()}})}>"New vector map"</button>
    <button disabled=locked on:click=move|_|state.invoke_vector(Request::Practice)>"Practice · Canal districts"</button>
    <Show when=move||state.open.with(Option::is_some)>
    <button disabled=move||locked()||state.open.with(|o|o.as_ref().is_none_or(|m|m.dirty)) on:click=move|_|{
    if let Some(m)=state.map(){
    let path=state.editor.workspace.with_untracked(|w|w.path.clone());
    let check=window().local_storage().ok().flatten().is_some_and(|s|m.map.eras.iter().all(|e|matches!(s.get_item(&format!("loreforge-atlas-sketch/v1/{path}/{}/{}",m.map.id,e.id)),Ok(None))));
    if !check{state.editor.message.set("Resolve all era sketches before upgrading.".into());return}
    if confirm("Back up v1 locally and replace this map with v2? Older apps cannot open it. Save or commit a separate backup first."){state.invoke_vector(Request::Upgrade{map:m.map.id.clone(),expected:m.token.clone()})}
    }
    }>"Upgrade this saved map…"</button>
    </Show></details>
    }
}
#[component]
pub(super) fn Explorer(state: AtlasState) -> impl IntoView {
    view! { <dock::Objects a=state/> }
}
#[component]
pub(super) fn Inspector(state: AtlasState) -> impl IntoView {
    view! { <div class="section" hidden=move||!state.vector.dock.get() aria-label="Vector inspector"><Dock a=state/></div> }
}

#[component]
pub(super) fn Studio(state: AtlasState) -> impl IntoView {
    let a = state;
    let v = a.vector;
    let delete_pending = RwSignal::new(false);
    // Any new document revision or pending edit invalidates the confirmation.
    Effect::new(move |_| {
        v.saved.track();
        v.preview.track();
        v.knots.track();
        delete_pending.set(false);
    });
    let layout = expect_context::<crate::presentation::Layout>();
    Effect::new(move |_| layout.canvas_focus.set(v.focus.get()));
    on_cleanup(move || layout.canvas_focus.set(false));
    let blocked = move || {
        !v.ready.get()
            || a.editor.busy.get()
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
    view! {
    <div class="module-toolbar vector-toolbar">
    <span class="crumb">"Vector / "<b>{move||v.saved.with(|d|d.as_ref().map(|d|d.doc.title.clone()))}</b></span>
    <button class="vector-delete-map" disabled=move||!a.can_delete_vector() title="Save or discard drafts and finish or cancel sketches before deleting a map" aria-expanded=move||delete_pending.get().to_string() aria-controls="vector-delete-confirmation" on:click=move|_|delete_pending.update(|open|*open = !*open)>"Delete map…"</button><div class="spacer"></div>
    <button on:click=move|_|{v.focus.update(|x|*x = !*x);}>{move||if v.focus.get(){"Exit focus"}else{"Focus canvas"}}</button>
    <button aria-pressed=move||v.dock.get().to_string() on:click=move|_|v.dock.update(|x|*x = !*x)>"Inspector"</button>
    <button aria-label="Zoom out" on:click=move|_|a.zoom_vector(0.8,None)>"−"</button>
    <button on:click=move|_|a.zoom_vector(0.,None)>"Fit"</button>
    <button aria-label="Zoom in" on:click=move|_|a.zoom_vector(1.25,None)>"+"</button>
    <select aria-label="Vector era" disabled=move||a.editor.busy.get()||v.preview.with(Option::is_some)||a.editor.sketch_at_risk.get() on:change=move|ev|a.choose_era(&event_target_value(&ev))>
    {move||v.saved.get().map(|d|d.doc.eras.iter().map(|e|view!{<option value=e.id.clone() prop:selected=e.id==a.era.get()>{e.name.clone()}</option>}).collect_view())}
    </select>
    <button disabled=move||blocked()||!v.can_step(false) on:click=move|_|a.history_vector("undo")>"Undo"</button>
    <button disabled=move||blocked()||!v.can_step(true) on:click=move|_|a.history_vector("redo")>"Redo"</button>
    <button disabled=blocked on:click=move|_|a.history_vector("save")>"Save Atlas"</button>
    <strong>{move||v.saved.with(|d|d.as_ref().map(|d|if d.view.conflict{"Conflict · save a copy"}else if d.view.dirty{"Local draft"}else{"Saved"}))}</strong>
    </div>
    <section class="vector-studio stage vector-stage" class:vector-focus=move||v.focus.get()>
    <recovery::Restore a/>
    <div class="vector-workspace">
    <div class="vector-row vector-instrument recessed" hidden=move||a.historical()>
    {tools::TOOLS.into_iter().map(|t| {
        let icon=match t {"Select"=>"cursor","Pan"=>"hand","Nodes"=>"nodes","Insert"=>"plus","Erase node"=>"minus","Measure"=>"ruler","Text"=>"file","Symbol"=>"star","Cut"=>"trash","Polygon"|"Rectangle"|"Ellipse"=>"vector",_=>"edit"};
        let hint=match t {"Select"=>"Select — click a shape; drag to move it","Nodes"=>"Nodes — select a shape; drag a point",_=>t};
        view!{<button disabled=blocked title=hint aria-label=t aria-pressed=move||(v.tool.get()==t).to_string() on:click=move|_|v.mode(t)><crate::presentation::Icon name=icon/><span class="visually-hidden">{t}</span></button>}
    }).collect_view()}
    </div>
    <div class="vector-editor-column">
    <div id="vector-delete-confirmation" class="vector-delete-review" role="group" aria-label="Confirm deletion of saved map" hidden=move||!delete_pending.get()>
    <div class="vector-review-text"><strong>{move||v.saved.with(|d|d.as_ref().map(|d|format!("Delete “{}”?",d.doc.title)))}</strong>
    <span>"This permanently removes the saved map. Other maps and raster assets are kept."</span></div>
    <div class="vector-row">
    <button disabled=move||!delete_pending.get()||!a.can_delete_vector() on:click=move|_|{delete_pending.set(false);a.delete_vector()}>"Confirm map deletion"</button>
    <button on:click=move|_|delete_pending.set(false)>"Cancel deletion"</button>
    </div></div>
    <div class="vector-row" hidden=move||v.pencil_drag()||v.knots.with(Vec::is_empty)||v.preview.with(Option::is_some)>
    <button disabled=blocked on:click=move|_|a.finish(false,false)>"Finish"</button>
    <button disabled=blocked on:click=move|_|a.finish(true,false)>"Close path"</button>
    <button disabled=blocked on:click=move|_|a.finish(true,true)>"Add island or hole"</button>
    <button disabled=blocked on:click=move|_|{v.step_point(false);}>"Back one point"</button>
    <button disabled=blocked on:click=move|_|v.cancel()>"Cancel sketch"</button>
    </div>
    <div class="vector-review" hidden=move||v.preview.with(Option::is_none) aria-label="Pending edit preview">
    <div class="vector-review-text" role="status"><b>"Review edit — apply or cancel to continue editing."</b>
    <strong>{move||v.preview.get().map(|d|d.view.notice.clone())}</strong></div>
    <div class="vector-row">
    <button class="primary" disabled=move||a.editor.busy.get() on:click=move|_|if let Some(d)=v.preview.get_untracked(){a.invoke_vector(Request::Apply{receipt:d.view.token.clone()})}>"Apply preview"</button>
    <button disabled=move||a.editor.busy.get() on:click=move|_|v.preview.set(None)>"Cancel preview"</button>
    </div></div>
    <div class="vector-main">
    <div class="vector-frame">
        <div class="ruler horizontal metal">{move||{let c=a.camera.get();(0..5).map(|i|view!{<span>{format!("{:.0}",c.world([c.w*f64::from(i)/4.,0.])[0])}</span>}).collect_view()}}</div>
        <div class="ruler vertical metal">{move||{let c=a.camera.get();(0..5).map(|i|view!{<span>{format!("{:.0}",c.world([0.,c.h*f64::from(i)/4.])[1])}</span>}).collect_view()}}</div>
        <Board a/>
    </div>

    </div>
    </div>
    </div>
    <div class="vector-bottom" role="status">{move||{
        let tool = if a.historical(){"Inspect date".into()}else{v.tool.get()};
        let msg = v.message.get();
        let hint = if v.preview_pending() {"Apply or cancel the preview".into()}
            else if !msg.is_empty() {msg}
            else if tool=="Select" {"Click a shape to select; drag to move; Nodes edits points".into()}
            else if tool=="Nodes" {"Select a shape first, then drag a node".into()}
            else {String::new()};
        format!("{} · {} selected · {:.0}% · {}",tool,v.selection.with(Vec::len),a.camera.get().zoom*100.,hint)
    }}</div>
    </section>
    }
}
