use std::{collections::BTreeSet, sync::Arc};

use leptos::prelude::*;
use loreforge_core::atlas::{DraftAction, Edit, Era, FeatureLink, MapSummary, OpenMap, Point};
use loreforge_core::chronology::{AtlasTarget, ChronologyEngine, DateRef, HistoricalState};
use serde::Serialize;

use crate::{
    chronology_ui::{ChronologyState, DateSelector},
    ui::Editor,
};

mod inspector;
mod sketch;
mod vector;
mod viewport;

use inspector::{FeatureInspector, MapSettings};
use sketch::Sketch;
use viewport::{Camera, Viewport};

#[derive(Clone, Copy)]
pub(crate) struct AtlasState {
    editor: Editor,
    chronology: ChronologyState,
    history: Memo<HistoricalView>,
    maps: RwSignal<Vec<MapSummary>>,
    open: RwSignal<Option<Arc<OpenMap>>>,
    vector: vector::State,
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

#[derive(Clone, Debug, Default, PartialEq, Eq)]
struct HistoricalView {
    inactive: BTreeSet<AtlasTarget>,
    active: Vec<HistoricalState>,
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
struct Expected<'a> {
    id: &'a str,
    expected: &'a str,
}

impl AtlasState {
    pub(crate) fn new(editor: Editor, chronology: ChronologyState) -> Self {
        let open: RwSignal<Option<Arc<OpenMap>>> = RwSignal::new(None);
        let vector = vector::State::new();
        // Recovery persists knots, not the outstanding native plan receipt.
        Effect::new(move |_| editor.vector_pending.set(vector.preview_pending()));
        let map_id = Memo::new(move |_| {
            open.with(|m| m.as_ref().map(|m| m.map.id.clone()))
                .or_else(|| vector.id())
        });
        let atlas_index = Memo::new(move |_| {
            let map = map_id.get()?;
            chronology.open.with(|open| {
                let engine = ChronologyEngine::new(&open.as_ref()?.document).ok()?;
                Some(engine.atlas_index(&map))
            })
        });
        let history = Memo::new(move |_| {
            let Some(date) = chronology.date.get() else {
                return HistoricalView::default();
            };
            atlas_index.with(|index| {
                let Some(index) = index else {
                    return HistoricalView::default();
                };
                let view = index.at(&date);
                HistoricalView {
                    inactive: view.inactive().cloned().collect(),
                    active: view.active().cloned().collect(),
                }
            })
        });
        let state = Self {
            editor,
            chronology,
            history,
            maps: RwSignal::new(Vec::new()),
            open,
            vector,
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
                state.vector.clear();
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
        Effect::new(move |_| {
            if !state.historical() || state.sketch.with(Option::is_some) {
                return;
            }
            let era_id = state.era.get();
            if let Some(map) = state.open.get() {
                if !state.era_visible(&map.map.id, &era_id) {
                    if let Some(era) = map
                        .map
                        .eras
                        .iter()
                        .find(|e| state.era_visible(&map.map.id, &e.id))
                    {
                        state.switch_era(era.id.clone());
                    }
                }
            }
        });
        state
    }

    fn historical(self) -> bool {
        self.chronology.date.with(Option::is_some)
    }

    fn era_visible(self, map: &str, era: &str) -> bool {
        self.history.with(|h| {
            !h.inactive.contains(&AtlasTarget::Era {
                map: map.into(),
                era: era.into(),
            })
        })
    }

    fn historical_target(self, kind: &str) -> Option<AtlasTarget> {
        let map = self
            .map()
            .map(|m| m.map.id.clone())
            .or_else(|| self.vector.id())?;
        let era = self.era.get_untracked();
        match kind {
            "feature" => {
                let feature = self.selected.get_untracked();
                (!feature.is_empty()).then_some(AtlasTarget::Feature { map, era, feature })
            }
            "layer" => {
                let layer = self.filter_layer.get_untracked();
                (!layer.is_empty()).then_some(AtlasTarget::Layer { map, era, layer })
            }
            _ => Some(AtlasTarget::Era { map, era }),
        }
    }

    fn add_validity(self, kind: &str) {
        if self.editor.locked() {
            return;
        }
        if self
            .chronology
            .open
            .with_untracked(|o| o.as_ref().is_none_or(|c| c.conflict))
        {
            self.editor
                .message
                .set("Load or resolve the chronology in Timeline first.".into());
            return;
        }
        let Some(target) = self.historical_target(kind) else {
            return;
        };
        let date = self.chronology.date.get_untracked();
        let axis = date
            .as_ref()
            .map(|m| m.axis.clone())
            .unwrap_or_else(|| self.chronology.axis.get_untracked());
        self.chronology.enter(None);
        self.chronology.prefill.set(Some(HistoricalState {
            id: String::new(),
            target,
            axis,
            from: date.map(|moment| DateRef::Moment { moment }),
            until: None,
            name: String::new(),
            owner: String::new(),
            condition: String::new(),
            events: Vec::new(),
        }));
    }

    pub(crate) fn open_history_target(self, target: AtlasTarget) {
        let map = target.map_id().to_owned();
        let era = target.era_id().to_owned();
        if self.editor.locked() {
            return;
        }
        self.editor.run(async move {
            self.list().await?;
            if self.is_vector(&map) {
                let feature = if let AtlasTarget::Feature { feature, .. } = &target {
                    feature.clone()
                } else {
                    String::new()
                };
                return self.vector_open(map, era, feature).await;
            }
            let opened: OpenMap = self.editor.call("atlas_open", Id { id: &map }).await?;
            if !target.exists_in(&opened.map) {
                return Err("The linked atlas era, layer or feature is missing.".into());
            }
            let mut focus = FeatureLink {
                map,
                map_title: String::new(),
                era,
                era_name: String::new(),
                feature: String::new(),
                name: String::new(),
            };
            if let AtlasTarget::Feature { feature, .. } = &target {
                focus.feature.clone_from(feature);
            }
            self.use_map(opened, Some(&focus));
            self.filter.set(String::new());
            self.filter_kind.set(String::new());
            self.filter_layer.set(match target {
                AtlasTarget::Layer { layer, .. } => layer,
                _ => String::new(),
            });
            self.page.set(0);
            self.editor.chronology_active.set(false);
            self.editor.atlas_active.set(true);
            self.list().await?;
            Ok(String::new())
        });
    }

    pub(crate) fn palette_maps(self, query: &str) -> Vec<(String, String)> {
        self.maps.with(|maps| {
            maps.iter()
                .filter(|map| map.title.to_lowercase().contains(query))
                .take(6)
                .map(|map| (map.id.clone(), map.title.clone()))
                .collect()
        })
    }

    pub(crate) fn palette_features(self, query: &str) -> Vec<(AtlasTarget, String)> {
        let era_id = self.era.get();
        let raster = self.open.with(|open| {
            let Some(map) = open.as_ref() else {
                return Vec::new();
            };
            let era = self.epoch_era(map, &era_id);
            era.features
                .iter()
                .filter(|(_, feature)| feature.name.to_lowercase().contains(query))
                .take(6)
                .map(|(id, feature)| {
                    (
                        AtlasTarget::Feature {
                            map: map.map.id.clone(),
                            era: era_id.clone(),
                            feature: id.clone(),
                        },
                        feature.name.clone(),
                    )
                })
                .collect()
        });
        if raster.is_empty() {
            self.vector.palette_features(&era_id, query)
        } else {
            raster
        }
    }

    pub(crate) fn palette_open_map(self, id: String) {
        self.open_id(id, None);
    }

    pub(crate) fn vector_section(self, launch: bool) -> bool {
        self.vector.id().is_some() || (launch && self.open.with(Option::is_none))
    }

    pub(crate) fn enter(self) {
        // Switching the launcher within Atlas does not change the workspace.
        // Reload only on entry, an epoch change or explicit Reload map list.
        if self.editor.locked() || self.editor.atlas_active.get_untracked() {
            return;
        }
        self.editor.chronology_active.set(false);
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
        self.vector.clear();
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
        if self.editor.locked() {
            return;
        }
        if id.is_empty() {
            self.open.set(None);
            self.vector.clear();
            self.sketch.set(None);
            return;
        }
        self.editor.run(async move {
            self.list().await?;
            if self.is_vector(&id) {
                let (era, item) = focus.map(|f| (f.era, f.feature)).unwrap_or_default();
                return self.vector_open(id, era, item).await;
            }
            let map = self.editor.call("atlas_open", Id { id: &id }).await?;
            self.use_map(map, focus.as_ref());
            self.editor.chronology_active.set(false);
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
        if self.chronology.date.with_untracked(Option::is_some) {
            return;
        }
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
        if self.chronology.date.with_untracked(Option::is_some) {
            return;
        }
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
pub(crate) fn AtlasPanel(
    state: AtlasState,
    inspector_open: RwSignal<bool>,
    vector_launch: RwSignal<bool>,
) -> impl IntoView {
    let title = RwSignal::new(String::new());
    let empty = Memo::new(move |_| state.open.with(Option::is_none) && state.vector.id().is_none());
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
                <div class="atlas-bar lf-aux-toolbar">
                    <label>"Map"
                        <select class:lf-control=true data-surface="well" aria-label="Map" disabled=move || editor.locked()
                            prop:value=move || state.open.with(|map| map.as_ref().map(|m| m.map.id.clone()).or_else(||state.vector.id()).unwrap_or_default())
                            on:change=move |ev| {
                                delete.set(false);
                                discard.set(false);
                                state.open_id(event_target_value(&ev), None);
                            }>
                            <option value="">"Select a map"</option>
                            {move || state.maps.get().into_iter().map(|map| {
                                let selected = state.open.with(|open| open.as_ref().is_some_and(|m| m.map.id == map.id))||state.vector.id().as_ref()==Some(&map.id);
                                let label = if map.recovery { format!("{} · recovered draft", map.title) } else { map.title };
                                view! { <option value=map.id prop:selected=selected>{label}</option> }
                            }).collect_view()}
                        </select>
                    </label>
                    <crate::material::Action name=crate::material::Name::new("lf-reload-map","Reload map list")
                    surface=crate::material::Surface::Raised intent=crate::material::Intent::Normal
                    state=crate::material::ButtonState { disabled:Some(Signal::derive(move || editor.busy.get())), ..Default::default() }
                    activate=Callback::new(move |()| state.refresh())/>
                    <form class="controls" on:submit=move |ev| {
                        ev.prevent_default();
                        if editor.locked() { return; }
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
                        <label>"Map name" <input class:lf-control=true data-surface="well" prop:value=move || title.get() maxlength="100"
                            on:input=move |ev| title.set(event_target_value(&ev))/></label>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || title.with(|name| name.trim().is_empty())>"Import PNG"</button>
                    </form>
                    <vector::Launch state title vector_launch/>
                </div>
                <Show when=move || (!state.sketch.with(Option::is_some) && state.vector.can_date()) || state.historical()>
                    <DateSelector state=state.chronology/>
                </Show>
                <p class="atlas-empty" hidden=move||!empty.get()>"Choose a saved map, start a blank drawing or try Canal districts."
                    <span class="lf-restore-map">" Use Show tools and enable map tools in Panels to restore the map picker."</span>
                </p>
                <Show when=move || state.open.with(Option::is_some) fallback=move || view! {
    <Show when=move||!empty.get()><vector::Studio state inspector_open/></Show>
                }>
                    <div class="atlas-bar">
                        <label>"Era"
                            <select class:lf-control=true data-surface="well" aria-label="Era" disabled=move || editor.busy.get() || editor.sketch_at_risk.get()
                                on:change=move |ev| state.switch_era(event_target_value(&ev))>
                                {move || state.open.with(|map| map.as_ref().map(|map| map.map.eras.iter().map(|era| {
                                    view! { <option value=era.id.clone() disabled=!state.era_visible(&map.map.id, &era.id) prop:selected=era.id == state.era.get()>{era.name.clone()}</option> }
                                }).collect_view()))}
                            </select>
                        </label>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.historical() || editor.busy.get() || state.sketch.with(Option::is_some)
                            || !state.open.with(|m| m.as_ref().is_some_and(|m| m.can_undo))
                            on:click=move |_| state.action(DraftAction::Undo)>"Undo"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.historical() || editor.busy.get() || state.sketch.with(Option::is_some)
                            || !state.open.with(|m| m.as_ref().is_some_and(|m| m.can_redo))
                            on:click=move |_| state.action(DraftAction::Redo)>"Redo"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" disabled=move || state.historical() || editor.busy.get() || state.sketch.with(Option::is_some)
                            || !state.open.with(|m| m.as_ref().is_some_and(|m| m.dirty && !m.conflict))
                            on:click=move |_| state.action(DraftAction::Save)>"Save atlas"</button>
                        <Show when=move || !state.historical() && state.open.with(|m| m.as_ref().is_some_and(|m| m.conflict))>
                            <strong role="status">"The saved map changed on disk. Recovery is available."</strong>
                            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                                on:click=move |_| state.action(DraftAction::SaveCopy)>"Save recovery copy"</button>
                        </Show>
                        <Show when=move || !state.historical() && state.open.with(|m| m.as_ref().is_some_and(|m| m.dirty))>
                            <span>"Recovery saved locally"</span>
                            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                                on:click=move |_| discard.update(|v| *v = !*v)>"Discard draft…"</button>
                            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" hidden=move || !discard.get() disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                                on:click=move |_| { discard.set(false); state.action(DraftAction::Discard); }>"Confirm discard"</button>
                        </Show>
                        <Show when=move || !state.historical() && state.open.with(|m| m.as_ref().is_some_and(|m| !m.dirty))>
                            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                                on:click=move |_| delete.update(|v| *v = !*v)>"Remove map…"</button>
                            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || !delete.get() disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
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
                    <div class="controls lf-validity">
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| state.add_validity("era")>"Set era validity"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || state.filter_layer.with(String::is_empty)
                            on:click=move |_| state.add_validity("layer")>"Set filtered layer validity"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || state.selected.with(String::is_empty)
                            on:click=move |_| state.add_validity("feature")>"Set selected feature validity"</button>
                    </div>
                    <p role="alert" hidden=move || !editor.sketch_at_risk.get()>"Sketch recovery failed. Apply this sketch before leaving the map or closing the window."</p>
                    <div class="atlas-layout" class:lf-no-inspector=move || !inspector_open.get()>
                        <section class="atlas-map" aria-label="Map controls and viewport">
                            <Viewport state/>
                            <Show when=move || !state.historical()><div class="lf-atlas-sections"><MapSettings state/></div></Show>
                        </section>
                        <crate::panels::Divider navigator=false/>
                        <div class="lf-atlas-inspector" hidden=move || !inspector_open.get()>
                            <Show when=move || !state.historical()><FeatureInspector state/></Show>
                            <Show when=move || state.historical()><HistoricalInspector state/></Show>
                        </div>
                    </div>
                </Show>
            </section>
        }
}

#[component]
fn HistoricalInspector(state: AtlasState) -> impl IntoView {
    view! {
        <aside aria-label="Historical geography">
            <h2>"Historical geography"</h2>
            <p>"Clear the date to edit map geometry."</p>
            <p hidden=move || state.open.with(|open| open.as_ref().is_none_or(|m| state.era_visible(&m.map.id, &state.era.get())))>
                "All mapped eras are outside their recorded validity."
            </p>
            {move || {
                let era = state.era.get();
                let selected = state.selected.get();
                let open = state.open.get();
                let Some(map) = open else { return ().into_any(); };
                if !state.era_visible(&map.map.id, &era) { return ().into_any(); }
                let target = AtlasTarget::Feature { map: map.map.id.clone(), era: era.clone(), feature: selected.clone() };
                let current = state.epoch_era(&map, &era);
                let feature = current.features.get(&selected).filter(|f| {
                    let layer = AtlasTarget::Layer { map: map.map.id.clone(), era: era.clone(), layer: f.layer.clone() };
                    current.layers.iter().any(|l| l.id == f.layer && l.visible)
                        && viewport::matches_feature(state, f)
                        && state.history.with(|h| !h.inactive.contains(&target) && !h.inactive.contains(&layer))
                });
                let linked = feature.map(|_| state.chronology.target_events(&target)).unwrap_or_default();
                let article = feature.and_then(|f| f.article.clone());
                let title = feature.map(|f| f.name.clone());
                let records = state.history.with(|h| h.active.iter().filter(|r| match &r.target {
                    AtlasTarget::Feature { .. } => feature.is_some() && r.target == target,
                    AtlasTarget::Layer { era: e, layer, .. } => e == &era
                        && current.layers.iter().any(|l| &l.id == layer && l.visible)
                        && feature.is_none_or(|f| f.layer == *layer),
                    AtlasTarget::Era { era: e, .. } => e == &era,
                }).take(40).cloned().collect::<Vec<_>>());
                view! {
                    <h3>{title}</h3>
                    {article.map(|id| view! {
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.editor.locked()
                            on:click=move |_| state.chronology.open_article(id.clone())>"Open wiki article"</button>
                    })}
                    {linked.into_iter().map(|(id, title)| view! {
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.editor.locked()
                            on:click=move |_| state.chronology.enter(Some(id.clone()))>{title}</button>
                    }).collect_view()}
                    {records.into_iter().map(|record| {
                        let event_ids = record.events.clone();
                        let name = record.name.clone();
                        let ownership = record.owner.clone();
                        let condition = record.condition.clone();
                        view! {
                            <section class="historical-state">
                                <strong>{name}</strong>
                                <p>{ownership}</p><p>{condition}</p>
                                {event_ids.into_iter().take(30).map(|id| {
                                    let title = state.chronology.open.with(|o| o.as_ref().and_then(|o| o.document.events.iter()
                                        .find(|e| e.id == id).map(|e| e.title.clone()))).unwrap_or_else(|| format!("Missing event · {id}"));
                                    view! { <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.editor.locked()
                                        on:click=move |_| state.chronology.enter(Some(id.clone()))>{title}</button> }
                                }).collect_view()}
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.editor.locked() || state.chronology.open.with(|o| o.as_ref().is_none_or(|c| c.conflict)) on:click=move |_| {
                                    state.chronology.enter(None);
                                    state.chronology.prefill.set(Some(record.clone()));
                                }>"Edit validity record"</button>
                            </section>
                        }
                    }).collect_view()}
                }.into_any()
            }}
        </aside>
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
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || atlas.editor.locked() on:click=move |_| load(0)>"Find on maps"</button>
            <div class="controls">
                {move || links.get().map(|items| {
                    if items.is_empty() { return view! { <span>"No saved atlas features on this page."</span> }.into_any(); }
                    items.into_iter().map(|link| {
                        let label = format!("{} · {} · {}", link.map_title, link.era_name, link.name);
                        view! { <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || atlas.editor.locked()
                            on:click=move |_| atlas.open_id(link.map.clone(), Some(link.clone()))>{label}</button> }
                    }).collect_view().into_any()
                })}
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || page.get() == 0 disabled=move || atlas.editor.locked()
                    on:click=move |_| load(page.get_untracked().saturating_sub(100))>"Previous"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || !links.with(|items| items.as_ref().is_some_and(|items| items.len() == 100))
                    disabled=move || atlas.editor.locked() on:click=move |_| load(page.get_untracked() + 100)>"Next"</button>
            </div>
        </Show>
    }
}
