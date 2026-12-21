use leptos::prelude::*;
use loreforge_core::atlas::{measure, Edit, Icon};

use super::{sketch::Kind, viewport::matches_feature, AtlasState, Measurement, Topology};

const PAGE: usize = 50;

#[component]
pub(super) fn FeatureInspector(state: AtlasState) -> impl IntoView {
    let editor = state.editor;
    let count = Memo::new(move |_| {
        state.open.with(|map| {
            map.as_ref().map_or(0, |map| {
                state
                    .epoch_era(map, &state.era.get())
                    .features
                    .values()
                    .filter(|f| matches_feature(state, f))
                    .count()
            })
        })
    });
    Effect::new(move |_| {
        let last = count.get().saturating_sub(1) / PAGE * PAGE;
        if state.page.get_untracked() > last {
            state.page.set(last);
        }
    });
    let removing = RwSignal::new(false);
    Effect::new(move |_| {
        state.selected.get();
        removing.set(false);
    });
    view! {
        <section class="atlas-inspector" aria-label="Geographical features">
            <h2>"Features"</h2>
            <div class="atlas-fields">
                <label>"Search by name"
                    <input class:lf-control=true data-surface="well" type="search" prop:value=move || state.filter.get() on:input=move |ev| {
                        state.filter.set(event_target_value(&ev));
                        state.page.set(0);
                    }/>
                </label>
                <label>"Layer"
                    <select class:lf-control=true data-surface="well" aria-label="Filter by layer" on:change=move |ev| {
                        state.filter_layer.set(event_target_value(&ev)); state.page.set(0);
                    }>
                        <option value="" prop:selected=move || state.filter_layer.with(String::is_empty)>"All layers"</option>
                        {move || state.open.with(|m| m.as_ref().map(|m| state.epoch_era(m, &state.era.get())
                            .layers.iter().map(|layer| {
                                view! { <option value=layer.id.clone() prop:selected=state.filter_layer.get() == layer.id>{layer.name.clone()}</option> }
                            }).collect_view()))}
                    </select>
                </label>
                <label>"Type"
                    <select class:lf-control=true data-surface="well" aria-label="Filter by type" on:change=move |ev| {
                        state.filter_kind.set(event_target_value(&ev)); state.page.set(0);
                    }>
                        <option value="" prop:selected=move || state.filter_kind.with(String::is_empty)>"All types"</option>
                        <option prop:selected=move || state.filter_kind.get() == "Marker">"Marker"</option>
                        <option prop:selected=move || state.filter_kind.get() == "Polyline">"Polyline"</option>
                        <option prop:selected=move || state.filter_kind.get() == "Territory">"Territory"</option>
                    </select>
                </label>
            </div>
            <div class="controls">
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                    on:click=move |_| state.sketch_begin(Kind::Marker, None)>"New marker"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                    on:click=move |_| state.sketch_begin(Kind::Line, None)>"New polyline"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || state.sketch.with(Option::is_some)
                    on:click=move |_| state.sketch_begin(Kind::Territory, None)>"New territory"</button>
            </div>
            <Show when=move || state.sketch.with(Option::is_some) fallback=move || view! {
                <div class="controls">
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() on:click=move |_| {
                        state.measurement.set(Measurement::Off);
                        state.topology.update(|mode| *mode = if matches!(mode, Topology::Move(_)) { Topology::Select } else { Topology::Move(None) });
                    }>{move || if matches!(state.topology.get(), Topology::Move(_)) { "Cancel move" } else { "Move vertex" }}</button>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() on:click=move |_| {
                        state.measurement.set(Measurement::Off);
                        state.topology.update(|mode| *mode = if *mode == Topology::Split { Topology::Select } else { Topology::Split });
                    }>{move || if state.topology.get() == Topology::Split { "Cancel split" } else { "Split edge" }}</button>
                </div>
                <p role="status">{move || match state.topology.get() {
                    Topology::Select => "",
                    Topology::Move(None) => "Choose a vertex. Shared borders move together.",
                    Topology::Move(Some(_)) => "Choose the new position for this vertex.",
                    Topology::Split => "Choose a point on an edge to split it in every feature that shares it.",
                }}</p>
                {move || state.open.with(|map| {
                    let map = map.as_ref()?;
                    let era = state.epoch_era(map, &state.era.get());
                    let id = state.selected.get();
                    let feature = era.features.get(&id)?;
                    let stats = measure(&feature.shape, &era.vertices, map.map.units_per_pixel);
                    let label = Kind::of(&feature.shape).name();
                    let unit = &map.map.unit;
                    let details = match Kind::of(&feature.shape) {
                        Kind::Marker => {
                            let [x, y] = era.vertices[feature.shape.vertices().next().expect("marker vertex")];
                            format!("X {x:.2} · Y {y:.2}")
                        }
                        Kind::Line => format!("Length ≈ {:.3} {unit}", stats.length),
                        Kind::Territory => format!("Area ≈ {:.3} {unit}² · Perimeter ≈ {:.3} {unit}", stats.area, stats.length),
                    };
                    let hidden = !era.layers.iter().any(|l| l.visible && l.id == feature.layer);
                    let name = feature.name.clone();
                    let article = feature.article.clone();
                    let edit_id = id.clone();
                    let era_id = era.id.clone();
                    Some(view! {
                        <section class="atlas-selection" aria-label="Selected feature">
                            <h3>{name}</h3>
                            <p>{label}" · "{details}</p>
                            <p hidden=!hidden>"This layer is hidden. Enable it in map settings to see this feature."</p>
                            <div class="controls">
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() on:click=move |_| state.sketch_begin(Kind::Marker, Some(edit_id.clone()))>"Edit feature"</button>
                                {article.map(|id| view! {
                                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| {
                                        let id = id.clone();
                                        editor.run(async move {
                                            editor.open_stable(&id).await?;
                                            Ok(String::new())
                                        });
                                    }>"Open linked article"</button>
                                })}
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" disabled=move || editor.busy.get() on:click=move |_| removing.update(|v| *v = !*v)>"Delete feature…"</button>
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || !removing.get() disabled=move || editor.busy.get() on:click=move |_| {
                                    removing.set(false);
                                    state.edit(Edit::DeleteFeature { era: era_id.clone(), id: id.clone() });
                                }>"Confirm feature deletion"</button>
                            </div>
                        </section>
                    })
                })}
            }>
                <SketchForm state/>
            </Show>
            <div class="controls">
                <span>{move || format!("{} matching features", count.get())}</span>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || state.page.get() == 0 on:click=move |_| state.page.update(|p| *p = p.saturating_sub(PAGE))>"Previous"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled={move || state.page.get() + PAGE >= count.get()} on:click=move |_| state.page.update(|p| *p += PAGE)>"Next"</button>
            </div>
            <nav class="atlas-results" aria-label="Feature results">
                {move || state.open.with(|map| map.as_ref().map(|map| {
                    let era = state.epoch_era(map, &state.era.get());
                    era.features.iter().filter(|(_, feature)| matches_feature(state, feature))
                        .skip(state.page.get()).take(PAGE).map(|(id, feature)| {
                            let id = id.clone();
                            let name = feature.name.clone();
                            let anchor = feature.shape.vertices().next().and_then(|id| era.vertices.get(id)).copied();
                            let active = id.clone();
                            view! {
                                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || state.selected.with(|current| (*current == active).to_string())
                                    disabled=move || editor.busy.get() on:click=move |_| {
                                        state.selected.set(id.clone());
                                        if let Some(p) = anchor { state.center(p); }
                                    }>{name}</button>
                            }
                        }).collect_view()
                }))}
            </nav>
        </section>
    }
}

#[component]
fn SketchForm(state: AtlasState) -> impl IntoView {
    let disabled = move || state.editor.busy.get();
    let style = move || {
        state.sketch.with(|s| {
            s.as_ref()
                .map_or_else(Default::default, |s| s.style.clone())
        })
    };
    let stale = move || {
        state.sketch.with(|s| {
            s.as_ref().is_some_and(|s| {
                state
                    .open
                    .with(|m| m.as_ref().is_some_and(|m| m.token != s.token))
            })
        })
    };
    view! {
        <form class="atlas-sketch atlas-fields" on:submit=move |ev| {
            ev.prevent_default(); state.sketch_apply();
        }>
            <h3>{move || state.sketch.with(|s| s.as_ref().map(|s| s.kind.name()))}</h3>
            <p>"Click the map or use a coordinate to add a point. Drag or use the arrow keys to pan."</p>
            <label>"Name"
                <input class:lf-control=true data-surface="well" required maxlength="100" disabled=disabled prop:value=move || state.sketch.with(|s| s.as_ref().map(|s| s.name.clone()))
                    on:input=move |ev| state.sketch_update(|s| s.name = event_target_value(&ev))/>
            </label>
            <label>"Layer"
                <select class:lf-control=true data-surface="well" disabled=disabled on:change=move |ev| state.sketch_update(|s| s.layer = event_target_value(&ev))>
                    {move || state.open.with(|map| map.as_ref().map(|map| state.epoch_era(map, &state.era.get())
                        .layers.iter().map(|layer| {
                            let id = layer.id.clone();
                            let selected = state.sketch.with(|s| s.as_ref().is_some_and(|s| s.layer == id));
                            view! { <option value=id prop:selected=selected>{layer.name.clone()}</option> }
                        }).collect_view()))}
                </select>
            </label>
            <p hidden=move || !state.open.with(|m| m.as_ref().is_some_and(|m| {
                let era=state.epoch_era(m,&state.era.get());
                state.sketch.with(|s| s.as_ref().is_some_and(|s| era.layers.iter().any(|l|l.id==s.layer && !l.visible)))
            }))>"This feature will be on a hidden layer."</p>
            <label>"Article slug"
                <input class:lf-control=true data-surface="well" maxlength="100" disabled=disabled placeholder="article-slug"
                    prop:value=move || state.sketch.with(|s| s.as_ref().map(|s| s.slug.clone()))
                    on:input=move |ev| state.sketch_update(|s| s.slug = event_target_value(&ev))/>
            </label>
            <Show when=move || state.sketch.with(|s| s.as_ref().is_some_and(|s| s.article.is_some()))>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| state.sketch_update(|s| { s.article = None; s.slug.clear(); })>"Remove article link"</button>
            </Show>
            <div class="controls">
                <label>"Fill"
                    <input class:lf-native-choice=true type="color" disabled=disabled prop:value=move || style().fill
                        on:input=move |ev| state.sketch_update(|s| s.style.fill = event_target_value(&ev))/>
                </label>
                <label>"Border"
                    <input class:lf-native-choice=true type="color" disabled=disabled prop:value=move || style().stroke
                        on:input=move |ev| state.sketch_update(|s| s.style.stroke = event_target_value(&ev))/>
                </label>
            </div>
            <label>"Fill opacity"
                <input class:lf-native-choice=true type="range" min="0" max="1" step=".05" disabled=disabled prop:value=move || style().opacity.to_string()
                    on:input=move |ev| state.sketch_update(|s| if let Ok(v) = event_target_value(&ev).parse() { s.style.opacity = v; })/>
            </label>
            <label>"Border opacity"
                <input class:lf-native-choice=true type="range" min="0" max="1" step=".05" disabled=disabled prop:value=move || style().stroke_opacity.to_string()
                    on:input=move |ev| state.sketch_update(|s| if let Ok(v) = event_target_value(&ev).parse() { s.style.stroke_opacity = v; })/>
            </label>
            <label>"Border width"
                <input class:lf-native-choice=true type="range" min="0" max="24" step=".5" disabled=disabled prop:value=move || style().width.to_string()
                    on:input=move |ev| state.sketch_update(|s| if let Ok(v) = event_target_value(&ev).parse() { s.style.width = v; })/>
            </label>
            <label><input class:lf-native-choice=true type="checkbox" disabled=disabled prop:checked=move || style().label
                on:change=move |ev| state.sketch_update(|s| s.style.label = event_target_checked(&ev))/>"Show label"</label>
            <Show when=move || state.sketch.with(|s| s.as_ref().is_some_and(|s| s.kind == Kind::Marker))>
                <label>"Icon"
                    <select class:lf-control=true data-surface="well" disabled=disabled on:change=move |ev| {
                        let icon = match event_target_value(&ev).as_str() {
                            "Diamond" => Icon::Diamond, "Square" => Icon::Square, "Star" => Icon::Star, _ => Icon::Circle,
                        };
                        state.sketch_update(|s| s.style.icon = icon);
                    }>
                        <option prop:selected=move || style().icon == Icon::Circle>"Circle"</option>
                        <option prop:selected=move || style().icon == Icon::Diamond>"Diamond"</option>
                        <option prop:selected=move || style().icon == Icon::Square>"Square"</option>
                        <option prop:selected=move || style().icon == Icon::Star>"Star"</option>
                    </select>
                </label>
            </Show>
            <label><input class:lf-native-choice=true type="checkbox" disabled=disabled prop:checked=move || state.sketch.with(|s| s.as_ref().is_some_and(|s| s.snap))
                on:change=move |ev| state.sketch_update(|s| s.snap = event_target_checked(&ev))/>"Share nearby vertices"</label>
            <Show when=move || state.sketch.with(|s| s.as_ref().is_some_and(|s| s.kind == Kind::Territory))>
                <label>"Drawing ring"
                    <select class:lf-control=true data-surface="well" disabled=disabled on:change=move |ev| {
                        let value = event_target_value(&ev);
                        if let Some((part, ring)) = value.split_once(':') {
                            if let Ok(part) = part.parse() {
                                state.sketch_update(|s| s.active = (part, ring.parse().ok()));
                            }
                        }
                    }>
                        {move || state.sketch.with(|s| s.as_ref().map(|s| {
                            s.parts.iter().enumerate().flat_map(|(part, p)| {
                                std::iter::once((part, None)).chain((0..p.holes.len()).map(move |hole| (part, Some(hole))))
                            }).map(|(part, hole)| {
                                let value = format!("{part}:{}", hole.map(|h| h.to_string()).unwrap_or_default());
                                let label = hole.map_or(format!("Part {} outer ring", part + 1), |h| format!("Part {} hole {}", part + 1, h + 1));
                                view! { <option value=value prop:selected=s.active == (part, hole)>{label}</option> }
                            }).collect_view()
                        }))}
                    </select>
                </label>
                <div class="controls">
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| state.sketch_update(|s| s.append_part(true))>"Add hole"</button>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| state.sketch_update(|s| s.append_part(false))>"Add territory part"</button>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| state.sketch_update(|s| s.remove_ring())>"Remove active ring"</button>
                </div>
            </Show>
            <div class="controls">
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| state.sketch_update(|s| { if let Some(r) = s.ring() { r.pop(); } })>"Remove last point"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" type="submit" disabled=move || disabled() || stale()>"Apply feature"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| state.sketch_cancel()>"Discard sketch"</button>
            </div>
            <p role="status" hidden=move || !stale()>"This sketch starts from a previous revision. Its points remain visible for reference."</p>
        </form>
    }
}

#[component]
pub(super) fn MapSettings(state: AtlasState) -> impl IntoView {
    let sections = expect_context::<crate::panels::Panels>().sections;
    let title = RwSignal::new(String::new());
    let unit = RwSignal::new(String::new());
    let scale = RwSignal::new(String::new());
    let era_name = RwSignal::new(String::new());
    let layer_name = RwSignal::new(String::new());
    let delete_era = RwSignal::new(false);
    let disabled = move || state.editor.busy.get() || state.sketch.with(Option::is_some);
    Effect::new(move |_| {
        if let Some(map) = state.open.get() {
            title.set(map.map.title.clone());
            unit.set(map.map.unit.clone());
            scale.set(map.map.units_per_pixel.to_string());
            era_name.set(state.epoch_era(&map, &state.era.get()).name.clone());
        }
        delete_era.set(false);
    });
    view! {
        <details class="atlas-settings lf-section" open=move || sections.atlas_settings.get()>
            <summary on:click=move |ev| crate::panels::toggle_section(sections.atlas_settings, &ev)>"Map settings and eras"</summary>
            <form class="controls" on:submit=move |ev| {
                ev.prevent_default();
                if let Ok(units_per_pixel) = scale.get_untracked().parse() {
                    state.edit(Edit::Settings { title: title.get_untracked(), unit: unit.get_untracked(), units_per_pixel });
                }
            }>
                <label>"Map name" <input class:lf-control=true data-surface="well" required disabled=disabled prop:value=move || title.get()
                    on:input=move |ev| title.set(event_target_value(&ev))/></label>
                <label>"Distance unit" <input class:lf-control=true data-surface="well" required disabled=disabled maxlength="32" prop:value=move || unit.get()
                    on:input=move |ev| unit.set(event_target_value(&ev))/></label>
                <label>"Units per image pixel" <input class:lf-control=true data-surface="well" required type="number" step="any" min="0.000000000001"
                    disabled=disabled prop:value=move || scale.get() on:input=move |ev| scale.set(event_target_value(&ev))/></label>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" disabled=disabled>"Apply map settings"</button>
            </form>
            <div class="controls">
                <label>"Era name" <input class:lf-control=true data-surface="well" disabled=disabled prop:value=move || era_name.get()
                    on:input=move |ev| era_name.set(event_target_value(&ev))/></label>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=disabled on:click=move |_| state.edit(Edit::RenameEra {
                    era: state.era.get_untracked(), name: era_name.get_untracked(),
                })>"Rename era"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=disabled on:click=move |_| state.edit(Edit::ForkEra {
                    from: state.era.get_untracked(), name: era_name.get_untracked(),
                })>"Copy to new era"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" disabled=move || disabled() || state.open.with(|m| m.as_ref().is_none_or(|m| m.map.eras.len() < 2))
                    on:click=move |_| delete_era.update(|v| *v = !*v)>"Delete era…"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" hidden=move || !delete_era.get() disabled=disabled
                    on:click=move |_| state.edit(Edit::DeleteEra { era: state.era.get_untracked() })>"Confirm era deletion"</button>
            </div>
        </details>
        <details class="lf-atlas-layers lf-section" open=move || sections.atlas_layers.get()>
            <summary on:click=move |ev| crate::panels::toggle_section(sections.atlas_layers, &ev)>"Layers"</summary>
            <form class="controls" on:submit=move |ev| {
                ev.prevent_default();
                state.edit(Edit::AddLayer { era: state.era.get_untracked(), name: layer_name.get_untracked() });
            }>
                <label>"Layer name" <input class:lf-control=true data-surface="well" disabled=disabled required prop:value=move || layer_name.get()
                    on:input=move |ev| layer_name.set(event_target_value(&ev))/></label>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=disabled>"Add layer"</button>
            </form>
            <ul class="atlas-layers">
                {move || state.open.with(|map| map.as_ref().map(|map| {
                    let era = state.epoch_era(map, &state.era.get());
                    era.layers.iter().enumerate().rev().map(|(index, layer)| {
                        let era = era.id.clone();
                        let layer = layer.clone();
                        let id = layer.id.clone();
                        let visible = layer.visible;
                        let top = index + 1 == state.epoch_era(map, &era).layers.len();
                        let initial_name = layer.name.clone();
                        let rename = RwSignal::new(initial_name.clone());
                        let for_visibility = layer.clone();
                        let for_rename = layer.clone();
                        let visibility_era = era.clone();
                        let rename_era = era.clone();
                        let lower_era = era.clone();
                        let upper_era = era.clone();
                        let lower = id.clone();
                        let upper = id.clone();
                        view! {
                            <li class="controls">
                                <label><input class:lf-native-choice=true type="checkbox" prop:checked=visible disabled=disabled
                                    on:change=move |ev| {
                                        let mut layer = for_visibility.clone();
                                        layer.visible = event_target_checked(&ev);
                                        state.edit(Edit::SetLayer { era: visibility_era.clone(), layer });
                                    }/>"Visible"</label>
                                <label>"Layer name" <input class:lf-control=true data-surface="well" disabled=disabled prop:value=move || rename.get()
                                    on:input=move |ev| rename.set(event_target_value(&ev))/></label>
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=disabled on:click=move |_| {
                                    let mut layer = for_rename.clone();
                                    layer.name = rename.get_untracked();
                                    state.edit(Edit::SetLayer { era: rename_era.clone(), layer });
                                }>"Rename"</button>
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || disabled() || top on:click=move |_| state.edit(Edit::ShiftLayer {
                                    era: upper_era.clone(), id: upper.clone(), up: true,
                                })>"Raise"</button>
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || disabled() || index == 0 on:click=move |_| state.edit(Edit::ShiftLayer {
                                    era: lower_era.clone(), id: lower.clone(), up: false,
                                })>"Lower"</button>
                                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" disabled=disabled on:click=move |_| state.edit(Edit::DeleteLayer { era: era.clone(), id: id.clone() })>"Remove empty layer"</button>
                            </li>
                        }
                    }).collect_view()
                }))}
            </ul>
        </details>
    }
}
