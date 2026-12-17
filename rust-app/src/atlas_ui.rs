use std::sync::Arc;

use leptos::prelude::*;
use loreforge_core::atlas::{DraftAction, Edit, Era, FeatureLink, MapSummary, OpenMap, Point};
use serde::Serialize;

use crate::ui::Editor;

mod inspector;
mod sketch;
mod viewport;

use inspector::{FeatureInspector, MapSettings};
use sketch::Sketch;
use viewport::{Camera, Viewport};

#[derive(Clone, Copy)]
pub(crate) struct AtlasState {
    editor: Editor,
    maps: RwSignal<Vec<MapSummary>>,
    open: RwSignal<Option<Arc<OpenMap>>>,
    era: RwSignal<String>,
    selected: RwSignal<String>,
    camera: RwSignal<Camera>,
    filter: RwSignal<String>,
    filter_layer: RwSignal<String>,
    filter_kind: RwSignal<String>,
    page: RwSignal<usize>,
    sketch: RwSignal<Option<Sketch>>,
    topology: RwSignal<Topology>,
    cursor: RwSignal<Option<Point>>,
    measurement: RwSignal<Measurement>,
}

#[derive(Clone, Default, PartialEq)]
enum Topology {
    #[default]
    Select,
    Move(Option<String>),
    Split,
}

#[derive(Clone, Copy, Default)]
enum Measurement {
    #[default]
    Off,
    Start,
    End(Point),
    Done(Point, Point),
}

#[derive(Serialize)]
struct Id<'a> {
    id: &'a str,
}

#[derive(Serialize)]
struct Stable<'a> {
    stable: &'a str,
}

#[derive(Serialize)]
struct Expected<'a> {
    id: &'a str,
    expected: &'a str,
}

impl AtlasState {
    pub(crate) fn new(editor: Editor) -> Self {
        let state = Self {
            editor,
            maps: RwSignal::new(Vec::new()),
            open: RwSignal::new(None),
            era: RwSignal::new(String::new()),
            selected: RwSignal::new(String::new()),
            camera: RwSignal::new(Camera::default()),
            filter: RwSignal::new(String::new()),
            filter_layer: RwSignal::new(String::new()),
            filter_kind: RwSignal::new(String::new()),
            page: RwSignal::new(0),
            sketch: RwSignal::new(None),
            topology: RwSignal::new(Topology::Select),
            cursor: RwSignal::new(None),
            measurement: RwSignal::new(Measurement::Off),
        };
        let seen = RwSignal::new(None);
        Effect::new(move |_| {
            let epoch = editor.atlas_epoch.get();
            if seen.get_untracked() != Some(epoch) {
                state.open.set(None);
                state.maps.set(Vec::new());
                state.sketch.set(None);
                state.selected.set(String::new());
            }
            if !editor.busy.get() && seen.get_untracked() != Some(epoch) {
                seen.set(Some(epoch));
                if editor.atlas_active.get_untracked() {
                    state.refresh();
                }
            }
        });
        state
    }

    pub(crate) fn enter(self) {
        if self.editor.locked() {
            return;
        }
        self.editor.atlas_active.set(true);
        self.refresh();
    }

    fn refresh(self) {
        self.editor.run(async move {
            self.list().await?;
            Ok(String::new())
        });
    }

    async fn list(self) -> Result<(), String> {
        self.maps.set(self.editor.empty("atlas_maps").await?);
        Ok(())
    }

    fn map(self) -> Option<Arc<OpenMap>> {
        self.open.get_untracked()
    }

    fn use_map(self, map: OpenMap, focus: Option<&FeatureLink>) {
        let previous = self.map();
        let same = previous
            .as_ref()
            .is_some_and(|old| old.map.id == map.map.id);
        let era_id = self.era.get_untracked();
        let era = focus
            .and_then(|link| map.map.eras.iter().find(|e| e.id == link.era))
            .or_else(|| {
                same.then(|| map.map.eras.iter().find(|e| e.id == era_id))
                    .flatten()
            })
            .unwrap_or(&map.map.eras[0]);
        let chosen = era.id.clone();
        let current = self.selected.get_untracked();
        let selected = focus
            .map(|link| link.feature.as_str())
            .or_else(|| same.then_some(current.as_str()))
            .filter(|id| era.features.contains_key(*id))
            .unwrap_or_default()
            .to_owned();
        let point = era
            .features
            .get(&selected)
            .and_then(|f| f.shape.vertices().next())
            .and_then(|id| era.vertices.get(id))
            .copied();
        let reset_layer = self.filter_layer.with_untracked(|filter| {
            !filter.is_empty() && !era.layers.iter().any(|l| l.id == *filter)
        });
        if reset_layer {
            self.filter_layer.set(String::new());
            self.page.set(0);
        }
        let raster = map.map.raster;
        self.open.set(Some(Arc::new(map)));
        self.era.set(chosen.clone());
        self.selected.set(selected);
        self.topology.set(Topology::Select);
        if !same || chosen != era_id {
            self.cursor.set(None);
            self.filter.set(String::new());
            self.filter_kind.set(String::new());
            self.filter_layer.set(String::new());
            self.page.set(0);
            self.measurement.set(Measurement::Off);
            self.load_sketch();
        }
        if !same {
            self.camera.update(|camera| camera.fit(raster));
        }
        if let Some(point) = point.filter(|_| focus.is_some()) {
            self.filter.set(String::new());
            self.filter_kind.set(String::new());
            self.filter_layer.set(String::new());
            self.center(point);
        }
    }

    fn open_id(self, id: String, focus: Option<FeatureLink>) {
        if id.is_empty() {
            self.open.set(None);
            self.sketch.set(None);
            return;
        }
        if self.editor.locked() {
            return;
        }
        self.editor.run(async move {
            let map = self.editor.call("atlas_open", Id { id: &id }).await?;
            self.use_map(map, focus.as_ref());
            self.editor.atlas_active.set(true);
            self.list().await?;
            Ok(String::new())
        });
    }

    fn switch_era(self, id: String) {
        self.era.set(id);
        self.cursor.set(None);
        self.selected.set(String::new());
        self.filter_layer.set(String::new());
        self.page.set(0);
        self.topology.set(Topology::Select);
        self.measurement.set(Measurement::Off);
        self.load_sketch();
    }

    fn epoch_era<'a>(self, map: &'a OpenMap, id: &str) -> &'a Era {
        map.map
            .eras
            .iter()
            .find(|e| e.id == id)
            .unwrap_or(&map.map.eras[0])
    }

    fn edit(self, edit: Edit) {
        let Some(map) = self.map() else {
            return;
        };
        self.editor.run(async move {
            self.edit_now(&map, edit).await?;
            Ok("Atlas edit stored in recovery.".into())
        });
    }

    async fn edit_now(self, map: &OpenMap, edit: Edit) -> Result<(), String> {
        #[derive(Serialize)]
        struct Request<'a> {
            #[serde(flatten)]
            target: Expected<'a>,
            edit: Edit,
        }
        let fork = matches!(edit, Edit::ForkEra { .. });
        let next: OpenMap = self
            .editor
            .call(
                "atlas_edit",
                Request {
                    target: Expected {
                        id: &map.map.id,
                        expected: &map.token,
                    },
                    edit,
                },
            )
            .await?;
        let new_era = next.map.eras.last().filter(|_| fork).map(|e| e.id.clone());
        self.use_map(next, None);
        if let Some(id) = new_era {
            self.switch_era(id);
        }
        Ok(())
    }

    fn action(self, action: DraftAction) {
        let Some(map) = self.map() else {
            return;
        };
        #[derive(Serialize)]
        struct Request<'a> {
            #[serde(flatten)]
            target: Expected<'a>,
            action: DraftAction,
        }
        self.editor.run(async move {
            let next = self
                .editor
                .call(
                    "atlas_action",
                    Request {
                        target: Expected {
                            id: &map.map.id,
                            expected: &map.token,
                        },
                        action,
                    },
                )
                .await?;
            if let Some(next) = next {
                self.use_map(next, None);
            } else {
                self.open.set(None);
                self.sketch.set(None);
            }
            self.list().await?;
            Ok(match action {
                DraftAction::Save => "Atlas saved to disk.",
                DraftAction::SaveCopy => {
                    "Saved a recovery copy. The original recovery draft is still available."
                }
                DraftAction::Discard => "Atlas recovery draft discarded.",
                DraftAction::Undo | DraftAction::Redo => "Atlas history updated.",
            }
            .into())
        });
    }

    fn center(self, point: Point) {
        if let Some(map) = self.map() {
            self.camera
                .update(|camera| camera.center(point, map.map.raster));
        }
    }
}

#[component]
pub(crate) fn AtlasPanel(state: AtlasState) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let delete = RwSignal::new(false);
    let discard = RwSignal::new(false);
    let editor = state.editor;
    Effect::new(move |_| {
        state.open.track();
        state.era.track();
        state.sketch.track();
        delete.set(false);
        discard.set(false);
    });
    view! {
        <section class="atlas" aria-label="Atlas" hidden=move || !editor.atlas_active.get()>
            <div class="atlas-bar">
                <label>"Map"
                    <select aria-label="Map" disabled=move || editor.busy.get() || editor.sketch_at_risk.get()
                        prop:value=move || state.open.with(|map| map.as_ref().map(|m| m.map.id.clone()).unwrap_or_default())
                        on:change=move |ev| {
                            delete.set(false);
                            discard.set(false);
                            state.open_id(event_target_value(&ev), None);
                        }>
                        <option value="">"Select a map"</option>
                        {move || state.maps.get().into_iter().map(|map| {
                            let selected = state.open.with(|open| open.as_ref().is_some_and(|m| m.map.id == map.id));
                            let label = if map.recovery { format!("{} · recovered draft", map.title) } else { map.title };
                            view! { <option value=map.id prop:selected=selected>{label}</option> }
                        }).collect_view()}
                    </select>
                </label>
                <button disabled=move || editor.busy.get() on:click=move |_| state.refresh()>"Reload map list"</button>
                <form class="controls" on:submit=move |ev| {
                    ev.prevent_default();
                    #[derive(Serialize)]
                    struct Import { title: String }
                    editor.run(async move {
                        let map: Option<OpenMap> = editor.call("atlas_import", Import { title: title.get_untracked() }).await?;
                        if let Some(map) = map {
                            state.use_map(map, None);
                            title.set(String::new());
                            state.list().await?;
                            return Ok("Imported the PNG map.".into());
                        }
                        Ok(String::new())
                    });
                }>
                    <label>"Map name" <input prop:value=move || title.get() maxlength="100"
                        on:input=move |ev| title.set(event_target_value(&ev))/></label>
                    <button disabled=move || editor.busy.get() || editor.sketch_at_risk.get() || title.with(|name| name.trim().is_empty())>"Import PNG"</button>
                </form>
            </div>
            <Show when=move || state.open.with(Option::is_some) fallback=|| view! {
                <p>"Select a map or import a static PNG to start drawing."</p>
            }>
                <div class="atlas-bar">
                    <label>"Era"
                        <select aria-label="Era" disabled=move || editor.busy.get() || editor.sketch_at_risk.get()
                            on:change=move |ev| state.switch_era(event_target_value(&ev))>
                            {move || state.open.with(|map| map.as_ref().map(|map| map.map.eras.iter().map(|era| {
                                view! { <option value=era.id.clone() prop:selected=era.id == state.era.get()>{era.name.clone()}</option> }
                            }).collect_view()))}
                        </select>
                    </label>
                    <button disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                        || !state.open.with(|m| m.as_ref().is_some_and(|m| m.can_undo))
                        on:click=move |_| state.action(DraftAction::Undo)>"Undo"</button>
                    <button disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                        || !state.open.with(|m| m.as_ref().is_some_and(|m| m.can_redo))
                        on:click=move |_| state.action(DraftAction::Redo)>"Redo"</button>
                    <button disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                        || !state.open.with(|m| m.as_ref().is_some_and(|m| m.dirty && !m.conflict))
                        on:click=move |_| state.action(DraftAction::Save)>"Save atlas"</button>
                    <Show when=move || state.open.with(|m| m.as_ref().is_some_and(|m| m.conflict))>
                        <strong role="status">"The saved map changed on disk. Recovery is available."</strong>
                        <button disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                            on:click=move |_| state.action(DraftAction::SaveCopy)>"Save recovery copy"</button>
                    </Show>
                    <Show when=move || state.open.with(|m| m.as_ref().is_some_and(|m| m.dirty))>
                        <span>"Recovery saved locally"</span>
                        <button disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                            on:click=move |_| discard.update(|v| *v = !*v)>"Discard draft…"</button>
                        <button hidden=move || !discard.get() disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                            on:click=move |_| { discard.set(false); state.action(DraftAction::Discard); }>"Confirm discard"</button>
                    </Show>
                    <Show when=move || state.open.with(|m| m.as_ref().is_some_and(|m| !m.dirty))>
                        <button disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                            on:click=move |_| delete.update(|v| *v = !*v)>"Remove map…"</button>
                        <button hidden=move || !delete.get() disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                            on:click=move |_| {
                                let Some(map) = state.map() else { return; };
                                delete.set(false);
                                editor.run(async move {
                                    editor.call::<()>("atlas_delete", Expected { id: &map.map.id, expected: &map.token }).await?;
                                    state.open.set(None);
                                    state.list().await?;
                                    Ok("Removed map metadata. Raster tiles remain in the workspace.".into())
                                });
                            }>"Confirm map removal"</button>
                    </Show>
                </div>
                <p role="alert" hidden=move || !editor.sketch_at_risk.get()>"Sketch recovery failed. Apply this sketch before leaving the map or closing the window."</p>
                <div class="atlas-layout">
                    <section class="atlas-map" aria-label="Map controls and viewport">
                        <Viewport state/>
                        <MapSettings state/>
                    </section>
                    <FeatureInspector state/>
                </div>
            </Show>
        </section>
    }
}

#[component]
pub(crate) fn ArticleMapLinks(atlas: AtlasState, stable: Signal<Option<String>>) -> impl IntoView {
    let page = RwSignal::new(0_usize);
    let links = RwSignal::new(None::<Vec<FeatureLink>>);
    Effect::new(move |_| {
        stable.get();
        atlas.editor.atlas_epoch.get();
        links.set(None);
        page.set(0);
    });
    let load = move |offset| {
        let Some(id) = stable.get_untracked() else {
            return;
        };
        #[derive(Serialize)]
        struct LinkQuery<'a> {
            stable: &'a str,
            offset: usize,
        }
        atlas.editor.run(async move {
            links.set(Some(
                atlas
                    .editor
                    .call(
                        "atlas_links",
                        LinkQuery {
                            stable: &id,
                            offset,
                        },
                    )
                    .await?,
            ));
            page.set(offset);
            Ok(String::new())
        });
    };
    view! {
        <Show when=move || stable.with(Option::is_some)>
            <h2>"Atlas features"</h2>
            <button disabled=move || atlas.editor.locked() on:click=move |_| load(0)>"Find on maps"</button>
            <div class="controls">
                {move || links.get().map(|items| {
                    if items.is_empty() { return view! { <span>"No saved atlas features on this page."</span> }.into_any(); }
                    items.into_iter().map(|link| {
                        let label = format!("{} · {} · {}", link.map_title, link.era_name, link.name);
                        view! { <button disabled=move || atlas.editor.locked()
                            on:click=move |_| atlas.open_id(link.map.clone(), Some(link.clone()))>{label}</button> }
                    }).collect_view().into_any()
                })}
                <button hidden=move || page.get() == 0 disabled=move || atlas.editor.locked()
                    on:click=move |_| load(page.get_untracked().saturating_sub(100))>"Previous"</button>
                <button hidden=move || !links.with(|items| items.as_ref().is_some_and(|items| items.len() == 100))
                    disabled=move || atlas.editor.locked() on:click=move |_| load(page.get_untracked() + 100)>"Next"</button>
            </div>
        </Show>
    }
}
