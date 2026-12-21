use std::{
    collections::BTreeSet,
    fmt::Write,
    sync::{Arc, Mutex},
};

use js_sys::{Array, Uint8Array};
use leptos::prelude::*;
use loreforge_core::atlas::{
    dist, project, Edit, Era, Icon, Point, Raster, Shape, Style, VertexInput, TILE,
};
use serde::Serialize;
use wasm_bindgen::{closure::Closure, JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::{Blob, BlobPropertyBag, Element, PointerEvent, ResizeObserver, Url};

use super::{sketch::Kind, AtlasState, Measurement, Topology};
use crate::api;

#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Camera {
    pub(super) x: f64,
    pub(super) y: f64,
    pub(super) zoom: f64,
    pub(super) w: f64,
    pub(super) h: f64,
    pub(super) fitted: bool,
}

impl Default for Camera {
    fn default() -> Self {
        Self {
            x: 0.0,
            y: 0.0,
            zoom: 1.0,
            w: 900.0,
            h: 540.0,
            fitted: true,
        }
    }
}

impl Camera {
    fn fit_zoom(self, image: Raster) -> f64 {
        (self.w / f64::from(image.width))
            .min(self.h / f64::from(image.height))
            .max(0.0001)
    }

    pub(super) fn fit(&mut self, image: Raster) {
        self.zoom = self.fit_zoom(image);
        self.center(
            [f64::from(image.width) / 2.0, f64::from(image.height) / 2.0],
            image,
        );
        self.fitted = true;
    }

    pub(super) fn center(&mut self, [x, y]: Point, image: Raster) {
        self.x = x - self.w / self.zoom / 2.0;
        self.y = y - self.h / self.zoom / 2.0;
        self.limit(image);
        self.fitted = false;
    }

    fn limit(&mut self, image: Raster) {
        let hw = self.w / self.zoom / 2.0;
        let hh = self.h / self.zoom / 2.0;
        self.x = self.x.clamp(-hw, f64::from(image.width) - hw);
        self.y = self.y.clamp(-hh, f64::from(image.height) - hh);
    }

    pub(super) fn pan(&mut self, dx: f64, dy: f64, image: Raster) {
        self.x -= dx / self.zoom;
        self.y -= dy / self.zoom;
        self.limit(image);
        self.fitted = false;
    }

    pub(super) fn zoom_at(&mut self, factor: f64, [sx, sy]: Point, image: Raster) {
        let [x, y] = self.world([sx, sy]);
        self.zoom =
            (self.zoom * factor).clamp(self.fit_zoom(image) / 4.0, self.fit_zoom(image).max(16.0));
        self.x = x - sx / self.zoom;
        self.y = y - sy / self.zoom;
        self.limit(image);
        self.fitted = false;
    }

    pub(super) fn world(self, [sx, sy]: Point) -> Point {
        [self.x + sx / self.zoom, self.y + sy / self.zoom]
    }

    fn viewbox(self) -> String {
        format!(
            "{} {} {} {}",
            self.x,
            self.y,
            self.w / self.zoom,
            self.h / self.zoom
        )
    }

    fn visible(self, bounds: [f64; 4]) -> bool {
        let margin = 120.0 / self.zoom;
        bounds[2] >= self.x - margin
            && bounds[0] <= self.x + self.w / self.zoom + margin
            && bounds[3] >= self.y - margin
            && bounds[1] <= self.y + self.h / self.zoom + margin
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
struct TileKey {
    generation: u32,
    asset: String,
    z: u32,
    x: u32,
    y: u32,
}

#[derive(Clone)]
struct TileImageData {
    key: TileKey,
    raster: Raster,
}

fn tiles(state: AtlasState) -> Vec<TileImageData> {
    if !state.editor.atlas_active.get() {
        return Vec::new();
    }
    let Some(map) = state.open.get() else {
        return Vec::new();
    };
    let camera = state.camera.get();
    let raster = map.map.raster;
    let generation = state.editor.workspace.with(|w| w.generation);
    let last = raster.last_level();
    let mut level = ((-camera.zoom.log2()).floor().max(0.0) as u32).min(last);
    // Bound mounted detail tiles even on very large external displays.
    while level < last {
        let span = f64::from(TILE << level) * camera.zoom;
        let columns = ((camera.w / span).ceil() + 1.0)
            .min(f64::from(raster.level(level).width.div_ceil(TILE)));
        let rows = ((camera.h / span).ceil() + 1.0)
            .min(f64::from(raster.level(level).height.div_ceil(TILE)));
        if columns * rows <= 160.0 {
            break;
        }
        level += 1;
    }
    let tile = |z, x, y| TileImageData {
        key: TileKey {
            generation,
            asset: map.map.asset.clone(),
            z,
            x,
            y,
        },
        raster,
    };
    let mut output = vec![tile(last, 0, 0)];
    if level < last {
        let span = f64::from(TILE << level);
        let [right, bottom] = camera.world([camera.w, camera.h]);
        let x_max =
            ((right / span).floor().max(0.0) as u32).min((raster.width - 1) / (TILE << level));
        let y_max =
            ((bottom / span).floor().max(0.0) as u32).min((raster.height - 1) / (TILE << level));
        let x_min = (camera.x / span).floor().max(0.0) as u32;
        let y_min = (camera.y / span).floor().max(0.0) as u32;
        for y in y_min..=y_max {
            for x in x_min..=x_max {
                output.push(tile(level, x, y));
            }
        }
    }
    output
}

#[component]
fn TileImage(tile: TileImageData) -> impl IntoView {
    let key = tile.key;
    let href = RwSignal::new(String::new());
    // None denotes a disposed tile while an IPC read is in flight.
    let lifecycle = Arc::new(Mutex::new(Some(String::new())));
    let drop_state = Arc::clone(&lifecycle);
    on_cleanup(move || {
        if let Ok(mut state) = drop_state.lock() {
            if let Some(url) = state.take().filter(|url| !url.is_empty()) {
                let _ = Url::revoke_object_url(&url);
            }
        }
    });
    #[derive(Serialize)]
    struct Fetch<'a> {
        generation: u32,
        asset: &'a str,
        z: u32,
        x: u32,
        y: u32,
    }
    let step = 1_u32 << key.z;
    let x = key.x * TILE * step;
    let y = key.y * TILE * step;
    let (w, h) = tile
        .raster
        .tile(key.z, key.x, key.y)
        .expect("visible atlas tile");
    let width = w * step;
    let height = h * step;
    let failed = RwSignal::new(false);
    let fallback = key.z == tile.raster.last_level();
    spawn_local(async move {
        let result = api::raw(
            "atlas_tile",
            Fetch {
                generation: key.generation,
                asset: &key.asset,
                z: key.z,
                x: key.x,
                y: key.y,
            },
        )
        .await
        .ok()
        .and_then(|raw| {
            let bytes = Uint8Array::new(&raw);
            let items = Array::of1(&bytes);
            let opts = BlobPropertyBag::new();
            opts.set_type("image/png");
            Blob::new_with_u8_array_sequence_and_options(&items, &opts).ok()
        })
        .and_then(|blob| Url::create_object_url_with_blob(&blob).ok());
        if let Ok(mut slot) = lifecycle.lock() {
            match (slot.as_mut(), result) {
                (Some(slot), Some(url)) => {
                    slot.clone_from(&url);
                    href.set(url);
                }
                (Some(_), None) => failed.set(true),
                (None, Some(url)) => {
                    let _ = Url::revoke_object_url(&url);
                }
                (None, None) => {}
            }
        }
    });
    view! {
        <Show when=move || !href.with(String::is_empty)>
            <image x=x y=y width=width height=height href=move || href.get() preserveAspectRatio="none"/>
        </Show>
        <Show when=move || fallback && failed.get()>
            <text x="6" y="20" fill="white">"Raster tile unavailable"</text>
        </Show>
    }
}

#[derive(Clone)]
struct Drawn {
    id: String,
    name: String,
    style: Style,
    anchor: Point,
    bounds: [f64; 4],
    path: Option<String>,
}

fn path_of(points: impl Iterator<Item = Point>, closed: bool, out: &mut String) {
    for (i, [x, y]) in points.enumerate() {
        let command = if i == 0 { 'M' } else { 'L' };
        let _ = write!(out, "{command}{x} {y} ");
    }
    if closed {
        out.push('Z');
    }
}

pub(super) fn matches_feature(state: AtlasState, feature: &loreforge_core::atlas::Feature) -> bool {
    let filter = state.filter.with(|s| s.trim().to_lowercase());
    let layer = state.filter_layer.get();
    let kind = state.filter_kind.get();
    (filter.is_empty() || feature.name.to_lowercase().contains(&filter))
        && (layer.is_empty() || layer == feature.layer)
        && (kind.is_empty() || kind == Kind::of(&feature.shape).name())
}

fn draw_features(state: AtlasState) -> Vec<Drawn> {
    let Some(map) = state.open.get() else {
        return Vec::new();
    };
    let era = state.epoch_era(&map, &state.era.get());
    if !state.era_visible(&map.map.id, &era.id) {
        return Vec::new();
    }
    let history = state.history.get();
    let (hidden_layers, hidden_features) =
        history
            .inactive
            .iter()
            .fold((BTreeSet::new(), BTreeSet::new()), |mut sets, target| {
                use loreforge_core::chronology::AtlasTarget;
                match target {
                    AtlasTarget::Layer { era: e, layer, .. } if e == &era.id => {
                        sets.0.insert(layer.as_str());
                    }
                    AtlasTarget::Feature {
                        era: e, feature, ..
                    } if e == &era.id => {
                        sets.1.insert(feature.as_str());
                    }
                    _ => {}
                }
                sets
            });
    let layers = era
        .layers
        .iter()
        .enumerate()
        .filter(|(_, l)| l.visible && !hidden_layers.contains(l.id.as_str()))
        .map(|(idx, layer)| (layer.id.as_str(), idx))
        .collect::<std::collections::BTreeMap<_, _>>();
    let mut features = era
        .features
        .iter()
        .filter_map(|(id, f)| {
            let layer = *layers.get(f.layer.as_str())?;
            (!hidden_features.contains(id.as_str()) && matches_feature(state, f))
                .then_some((layer, id, f))
        })
        .collect::<Vec<_>>();
    features.sort_by_key(|(layer, id, _)| (*layer, *id));
    features
        .into_iter()
        .filter_map(|(_, id, f)| {
            let mut points = f.shape.vertices().map(|id| era.vertices[id]);
            let [x, y] = points.next()?;
            let bounds = points.fold([x, y, x, y], |[left, top, right, bottom], [x, y]| {
                [left.min(x), top.min(y), right.max(x), bottom.max(y)]
            });
            let mut path = String::new();
            let lookup = |id: &String| era.vertices[id];
            match &f.shape {
                Shape::Marker(_) => {}
                Shape::Line(line) => path_of(line.iter().map(lookup), false, &mut path),
                Shape::Territory(parts) => {
                    for part in parts {
                        path_of(part.outer.iter().map(lookup), true, &mut path);
                        for hole in &part.holes {
                            path_of(hole.iter().map(lookup), true, &mut path);
                        }
                    }
                }
            }
            Some(Drawn {
                id: id.clone(),
                name: f.name.clone(),
                style: f.style.clone(),
                anchor: [x, y],
                bounds,
                path: (!path.is_empty()).then_some(path),
            })
        })
        .collect()
}

#[component]
fn FeatureDrawing(drawn: Drawn, state: AtlasState, zoom: Memo<f64>) -> impl IntoView {
    let [x, y] = drawn.anchor;
    let id = drawn.id.clone();
    let style = drawn.style;
    let fill = style.fill.clone();
    let stroke = style.stroke.clone();
    let icon = match style.icon {
        Icon::Circle => "M-6 0 a6 6 0 1 0 12 0 a6 6 0 1 0 -12 0Z",
        Icon::Square => "M-6 -6H6V6H-6Z",
        Icon::Diamond => "M0 -8L8 0 0 8 -8 0Z",
        Icon::Star => {
            "M0 -9L2.3 -2.9 8.6 -2.8 3.6 1.3 5.3 7.3 0 3.8 -5.3 7.3 -3.6 1.3 -8.6 -2.8 -2.3 -2.9Z"
        }
    };
    let marker_transform = move || format!("translate({x} {y}) scale({})", 1.0 / zoom.get());
    let label = style.label;
    view! {
        <g data-feature=drawn.id class:atlas-selected=move || state.selected.with(|selected| *selected == id)>
            {drawn.path.map(|path| {
                let fill = if path.contains('Z') { fill.clone() } else { "none".into() };
                view! { <path d=path fill=fill fill-rule="evenodd" fill-opacity=style.opacity
                    stroke=stroke.clone() stroke-width=style.width stroke-opacity=style.stroke_opacity vector-effect="non-scaling-stroke"/> }.into_any()
            }).unwrap_or_else(|| view! { <path d=icon transform=marker_transform fill=fill
                fill-rule="evenodd" fill-opacity=style.opacity stroke=stroke stroke-width=style.width stroke-opacity=style.stroke_opacity
                vector-effect="non-scaling-stroke"/> }.into_any())}
            {label.then(|| view! {
                <text class="atlas-feature-label" transform=marker_transform x="9" y="-7">{drawn.name}</text>
            })}
        </g>
    }
}

fn sketch_path(state: AtlasState) -> (String, Vec<Point>) {
    let (Some(sketch), Some(map)) = (state.sketch.get(), state.open.get()) else {
        return Default::default();
    };
    let era = state.epoch_era(&map, &state.era.get());
    let position = |vertex: &VertexInput| match vertex {
        VertexInput::Existing(id) => era.vertices.get(id).copied(),
        VertexInput::New(point) => Some(*point),
    };
    let mut path = String::new();
    let mut handles = Vec::new();
    for part in sketch.parts {
        for ring in std::iter::once(part.outer).chain(part.holes) {
            let points = ring.iter().filter_map(position).collect::<Vec<_>>();
            path_of(
                points.iter().copied(),
                sketch.kind == Kind::Territory && points.len() >= 3,
                &mut path,
            );
            handles.extend(points);
        }
    }
    (path, handles)
}

#[derive(Clone, Copy)]
struct Drag {
    id: i32,
    start: Point,
    last: Point,
    panning: bool,
}

fn screen(event: &web_sys::MouseEvent, element: &Element) -> Point {
    let rect = element.get_bounding_client_rect();
    [
        f64::from(event.client_x()) - rect.left() - f64::from(element.client_left()),
        f64::from(event.client_y()) - rect.top() - f64::from(element.client_top()),
    ]
}

// Keep search results for hidden features, but only hit-test displayed geometry.
fn visible_features(
    state: AtlasState,
    era: &Era,
) -> impl Iterator<Item = (&String, &loreforge_core::atlas::Feature)> {
    let layers: BTreeSet<_> = era
        .layers
        .iter()
        .filter(|layer| layer.visible)
        .map(|layer| &layer.id)
        .collect();
    era.features
        .iter()
        .filter(move |(_, f)| layers.contains(&f.layer) && matches_feature(state, f))
}

fn visible_vertices(state: AtlasState, era: &Era) -> BTreeSet<&String> {
    visible_features(state, era)
        .flat_map(|(_, feature)| feature.shape.vertices())
        .collect()
}

fn pick(state: AtlasState, point: Point, feature: Option<String>) {
    let Some(map) = state.map() else {
        return;
    };
    if state.editor.busy.get_untracked() || !map.map.raster.contains(point) {
        return;
    }
    state.cursor.set(Some(point));
    if state.chronology.date.with_untracked(Option::is_some) {
        state.selected.set(feature.unwrap_or_default());
        return;
    }
    let era = state.epoch_era(&map, &state.era.get_untracked());
    let radius = 11.0 / state.camera.get_untracked().zoom;
    let nearest = || {
        visible_vertices(state, era)
            .into_iter()
            .map(|id| (dist(point, era.vertices[id]), id))
            .filter(|(d, _)| *d < radius)
            .min_by(|a, b| a.0.total_cmp(&b.0))
            .map(|(_, id)| id.clone())
    };
    if state.sketch.with_untracked(Option::is_some) {
        let snap = state
            .sketch
            .with_untracked(|s| s.as_ref().is_some_and(|s| s.snap));
        state.add_sketch_point(point, if snap { nearest() } else { None });
        return;
    }
    match state.measurement.get_untracked() {
        Measurement::Start | Measurement::Done(_, _) => {
            state.measurement.set(Measurement::End(point));
            return;
        }
        Measurement::End(a) => {
            state.measurement.set(Measurement::Done(a, point));
            return;
        }
        Measurement::Off => {}
    }
    match state.topology.get_untracked() {
        Topology::Select => state.selected.set(feature.unwrap_or_default()),
        Topology::Move(None) => {
            if let Some(id) = nearest() {
                state.topology.set(Topology::Move(Some(id)));
            } else {
                state
                    .editor
                    .message
                    .set("Choose a visible vertex within eleven screen pixels.".into());
            }
        }
        Topology::Move(Some(id)) => {
            state.edit(Edit::MoveVertex {
                era: era.id.clone(),
                id,
                point,
            });
            state.topology.set(Topology::Select);
        }
        Topology::Split => {
            if let Some((from, to)) = nearest_edge(state, era, point, radius, feature.as_deref()) {
                state.edit(Edit::SplitEdge {
                    era: era.id.clone(),
                    from,
                    to,
                    point,
                });
                state.topology.set(Topology::Select);
            } else {
                state
                    .editor
                    .message
                    .set("Choose a point near the interior of a visible edge.".into());
            }
        }
    }
}

fn nearest_edge(
    state: AtlasState,
    era: &loreforge_core::atlas::Era,
    p: Point,
    radius: f64,
    only: Option<&str>,
) -> Option<(String, String)> {
    let mut best = radius;
    let mut result = None;
    let mut ring = |vertices: &[String], closed: bool| {
        let count = vertices.len().saturating_sub(usize::from(!closed));
        for (from, to) in vertices
            .iter()
            .zip(vertices.iter().cycle().skip(1))
            .take(count)
        {
            if let Some(on_edge) = project(era.vertices[from], era.vertices[to], p) {
                let d = dist(p, on_edge);
                if d < best {
                    best = d;
                    result = Some((from.clone(), to.clone()));
                }
            }
        }
    };
    for (id, feature) in visible_features(state, era) {
        if only.is_some_and(|only| only != id) {
            continue;
        }
        match &feature.shape {
            Shape::Marker(_) => {}
            Shape::Line(line) => ring(line, false),
            Shape::Territory(parts) => {
                for part in parts {
                    ring(&part.outer, true);
                    for hole in &part.holes {
                        ring(hole, true);
                    }
                }
            }
        }
    }
    result
}

#[component]
pub(super) fn Viewport(state: AtlasState) -> impl IntoView {
    let container = NodeRef::<leptos::html::Div>::new();
    let labels = RwSignal::new(true);
    let drag = RwSignal::new(None::<Drag>);
    let x = RwSignal::new(String::new());
    let y = RwSignal::new(String::new());
    let scale = move |factor| {
        if let Some(map) = state.map() {
            state
                .camera
                .update(|c| c.zoom_at(factor, [c.w / 2.0, c.h / 2.0], map.map.raster));
        }
    };
    let coords = move || {
        let parse = |input: RwSignal<String>| input.get_untracked().parse::<f64>().ok();
        let point = [parse(x)?, parse(y)?];
        state.map()?.map.raster.contains(point).then_some(point)
    };
    let resize = StoredValue::new_local(None::<(ResizeObserver, Closure<dyn FnMut()>)>);
    Effect::new(move |_| {
        let Some(node) = container.get() else {
            return;
        };
        if resize.with_value(Option::is_some) {
            return;
        }
        let callback = Closure::wrap(Box::new(move || {
            let Some(node) = container.get_untracked() else {
                return;
            };
            let Some(map) = state.map() else {
                return;
            };
            let bounds = node.get_bounding_client_rect();
            let w = bounds.width() - 2.0 * f64::from(node.client_left());
            let h = bounds.height() - 2.0 * f64::from(node.client_top());
            if w < 1.0 || h < 1.0 {
                return;
            }
            state.camera.update(|camera| {
                let point = camera.world([camera.w / 2.0, camera.h / 2.0]);
                camera.w = w;
                camera.h = h;
                if camera.fitted {
                    camera.fit(map.map.raster);
                } else {
                    camera.center(point, map.map.raster);
                }
            });
        }) as Box<dyn FnMut()>);
        if let Ok(observer) = ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&node);
            resize.set_value(Some((observer, callback)));
        }
    });
    on_cleanup(move || {
        resize.with_value(|entry| {
            if let Some((observer, _)) = entry {
                observer.disconnect();
            }
        });
    });
    let drawn = StoredValue::new_local(Vec::<Drawn>::new());
    let drawn_version = RwSignal::new(0_u32);
    Effect::new(move |_| {
        if !state.editor.atlas_active.get() {
            return;
        }
        drawn.set_value(draw_features(state));
        drawn_version.update(|version| *version = version.wrapping_add(1));
    });
    let zoom = Memo::new(move |_| state.camera.get().zoom);
    let handles = Memo::new(move |_| {
        if !state.editor.atlas_active.get() || state.historical() {
            return Vec::new();
        }
        if state.topology.get() == Topology::Select
            && !state.sketch.with(|s| s.as_ref().is_some_and(|s| s.snap))
        {
            return Vec::new();
        }
        let Some(map) = state.open.get() else {
            return Vec::new();
        };
        let era = state.epoch_era(&map, &state.era.get());
        visible_vertices(state, era)
            .into_iter()
            .map(|id| (id.clone(), era.vertices[id]))
            .collect::<Vec<_>>()
    });
    let preview = Memo::new(move |_| {
        if !state.editor.atlas_active.get() || state.historical() {
            (String::new(), Vec::new())
        } else {
            sketch_path(state)
        }
    });
    let feature_handle = move || {
        if !state.editor.atlas_active.get() {
            return Vec::new();
        }
        let Some(map) = state.open.get() else {
            return Vec::new();
        };
        let era = state.epoch_era(&map, &state.era.get());
        let topo = state.topology.get();
        let selected = state.selected.get();
        let cam = state.camera.get();
        let active: BTreeSet<_> = era
            .features
            .get(&selected)
            .into_iter()
            .flat_map(|f| f.shape.vertices())
            .collect();
        handles.with(|vertices| {
            vertices
                .iter()
                .filter(|(_, [x, y])| cam.visible([*x, *y, *x, *y]))
                .take(1500)
                .map(|(id, p)| {
                    let selected =
                        matches!(&topo,Topology::Move(Some(v)) if v==id) || active.contains(id);
                    (id.clone(), *p, selected)
                })
                .collect::<Vec<_>>()
        })
    };
    view! {
        <div class="controls atlas-tools lf-material-group" data-surface="instrument" data-density="compact" role="group" aria-label="Map instruments">
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Zoom out" on:click=move |_| scale(0.8)>"−"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Zoom in" on:click=move |_| scale(1.25)>"+"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" class="lf-tool-icon" on:click=move |_| if let Some(map) = state.map() {
                state.camera.update(|cam| cam.fit(map.map.raster));
            }><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M12 2v5m0 10v5M2 12h5m10 0h5M12 7l4 5-4 5-4-5z"/><circle cx="12" cy="12" r="9"/></svg>"Fit map"</button>
            <label><input class:lf-native-choice=true type="checkbox" prop:checked=move || labels.get()
                on:change=move |ev| labels.set(event_target_checked(&ev))/>"Map labels"</label>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" class="lf-quick-trigger" popovertarget="lf-quick-map">"Map tools"</button>
            <div id="lf-quick-map" popover="auto" class="lf-quick" role="group" aria-label="Map tools">
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| scale(0.8)>"Zoom out"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| scale(1.25)>"Zoom in"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| if let Some(map) = state.map() {
                    state.camera.update(|cam| cam.fit(map.map.raster));
                }>"Fit map"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-pressed=move || labels.get().to_string()
                    on:click=move |_| labels.update(|value| *value = !*value)>"Labels"</button>
            </div>
            <form class="controls" on:submit=move |ev| {
                ev.prevent_default();
                if let Some(point) = coords() { state.center(point); state.cursor.set(Some(point)); }
                else { state.editor.message.set("Enter X and Y inside the map.".into()); }
            }>
                <label>"X" <input class:lf-control=true data-surface="well" type="number" step="any" prop:value=move || x.get()
                    on:input=move |ev| x.set(event_target_value(&ev))/></label>
                <label>"Y" <input class:lf-control=true data-surface="well" type="number" step="any" prop:value=move || y.get()
                    on:input=move |ev| y.set(event_target_value(&ev))/></label>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal">"Go to coordinates"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || state.editor.busy.get()
                    on:click=move |_| {
                        if let Some(point) = coords() { pick(state, point, None); state.center(point); }
                        else { state.editor.message.set("Enter X and Y inside the map.".into()); }
                    }>"Use point"</button>
            </form>
        </div>
        <div class="atlas-viewport" node_ref=container tabindex="0" role="region"
            aria-label="Interactive map. Drag or use arrow keys to pan. Use plus and minus to zoom."
            on:contextmenu=move |ev| ev.prevent_default()
            on:wheel=move |ev: web_sys::WheelEvent| {
                if let (Some(node), Some(map)) = (container.get_untracked(), state.map()) {
                    ev.prevent_default();
                    let p = screen(&ev, &node);
                    let delta = ev.delta_y() * match ev.delta_mode() {1=>16.0,2=>f64::from(node.client_height()),_=>1.0};
                    state.camera.update(|c| c.zoom_at((-delta * 0.0015).clamp(-0.8, 0.8).exp(), p, map.map.raster));
                }
            }
            on:keydown=move |ev: web_sys::KeyboardEvent| {
                if ev.ctrl_key() || ev.meta_key() || ev.alt_key() || ev.is_composing() || ev.default_prevented() { return; }
                let delta = match ev.key().as_str() {
                    "ArrowLeft" => [75.0, 0.0],
                    "ArrowRight" => [-75.0, 0.0],
                    "ArrowUp" => [0.0, 75.0],
                    "ArrowDown" => [0.0, -75.0],
                    "+" | "=" => { scale(1.25); ev.prevent_default(); return; }
                    "-" => { scale(0.8); ev.prevent_default(); return; }
                    _ => return,
                };
                ev.prevent_default();
                if let Some(map) = state.map() {
                    state.camera.update(|c| c.pan(delta[0], delta[1], map.map.raster));
                }
            }
            on:pointerdown=move |ev: PointerEvent| {
                if drag.with_untracked(Option::is_some) || !matches!(ev.button(), 0..=2) { return; }
                if let Some(node) = container.get_untracked() {
                    let p = screen(&ev, &node);
                    let panning = ev.button() != 0;
                    if panning { let _ = node.set_pointer_capture(ev.pointer_id()); }
                    drag.set(Some(Drag { id: ev.pointer_id(), start: p, last: p, panning }));
                }
            }
            on:pointermove=move |ev: PointerEvent| {
                let (Some(node), Some(map)) = (container.get_untracked(), state.map()) else { return; };
                let p = screen(&ev, &node);
                if let Some(mut current) = drag.get_untracked().filter(|d| d.id == ev.pointer_id()) {
                    if !current.panning && dist(p, current.start) > 4.0 {
                        current.panning = true;
                        let _ = node.set_pointer_capture(current.id);
                    }
                    if current.panning {
                        state.camera.update(|c| c.pan(p[0] - current.last[0], p[1] - current.last[1], map.map.raster));
                        current.last = p;
                        drag.set(Some(current));
                    }
                }
            }
            on:pointerleave=move |_| {
                if !drag.with_untracked(|d| d.is_some_and(|d| d.panning)) { drag.set(None); }
            }
            on:pointercancel=move |ev: PointerEvent| {
                if drag.with_untracked(|d| d.is_some_and(|d| d.id == ev.pointer_id())) { drag.set(None); }
            }
            on:lostpointercapture=move |ev: PointerEvent| {
                if drag.with_untracked(|d| d.is_some_and(|d| d.id == ev.pointer_id())) { drag.set(None); }
            }
            on:pointerup=move |ev: PointerEvent| {
                let Some(current) = drag.get_untracked().filter(|d| d.id == ev.pointer_id()) else { return; };
                drag.set(None);
                if current.panning { return; }
                let Some(node) = container.get_untracked() else { return; };
                let feature = ev.target().and_then(|e| e.dyn_into::<Element>().ok())
                    .and_then(|e| e.closest("[data-feature]").ok().flatten())
                    .and_then(|e| e.get_attribute("data-feature"));
                let p = state.camera.get_untracked().world(screen(&ev, &node));
                x.set(p[0].to_string());
                y.set(p[1].to_string());
                pick(state, p, feature);
            }>
            <svg class="atlas-svg" class:hide-labels=move || !labels.get() viewBox=move || state.camera.get().viewbox() aria-hidden="true">
                <defs>
                    <clipPath id="atlas-raster-bounds">
                        <rect width=move || state.open.with(|m| m.as_ref().map_or(0, |m| m.map.raster.width))
                            height=move || state.open.with(|m| m.as_ref().map_or(0, |m| m.map.raster.height))/>
                    </clipPath>
                </defs>
                <g clip-path="url(#atlas-raster-bounds)">
                    <For each=move || tiles(state) key=|tile| tile.key.clone() children=move |tile| view! { <TileImage tile/> }/>
                </g>
                <For each=move || {
                    // Reconcile integer keys on pan. Clone paths only as overlays enter the viewport.
                    let version=drawn_version.get();
                    let c = state.camera.get();
                    drawn.with_value(|items| items.iter().enumerate().filter(|(_,f)| c.visible(f.bounds))
                        .map(|(idx,_)|(version,idx)).collect::<Vec<_>>())
                } key=|key| *key children=move |(_,idx)| {
                    let drawn=drawn.with_value(|items|items[idx].clone());
                    view! { <FeatureDrawing drawn state zoom/> }
                }/>
                <path class="atlas-sketch-path" d=move || preview.with(|data| data.0.clone()) vector-effect="non-scaling-stroke"/>
                <For each=move || preview.with(|data| data.1.iter().copied().enumerate().collect::<Vec<_>>())
                    key=|(i, [x, y])| (*i, x.to_bits(), y.to_bits()) children=move |(_, [x, y])| view! {
                        <circle class="atlas-sketch-point" cx=x cy=y r=move || 4.0 / zoom.get()/>
                    }/>
                <For each=feature_handle key=|(id, [x, y], active)| (id.clone(), x.to_bits(), y.to_bits(), *active)
                    children=move |(_, [x, y], active)| view! {
                        <circle class="atlas-handle" class:active=active cx=x cy=y r=move || 3.0 / zoom.get()/>
                    }/>
                {move || match state.measurement.get() {
                    Measurement::End([x, y]) => Some(view! {
                        <circle class="atlas-sketch-point" cx=x cy=y r=move || 4.0 / zoom.get()/>
                    }.into_any()),
                    Measurement::Done([x, y], [u, v]) => Some(view! {
                        <line class="atlas-sketch-path" x1=x y1=y x2=u y2=v vector-effect="non-scaling-stroke"/>
                    }.into_any()),
                    _ => None,
                }}
            </svg>
        </div>
        <div class="controls atlas-readout lf-material-group" data-surface="instrument" role="group" aria-label="Map measures">
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" class="lf-tool-icon" aria-pressed=move || (!matches!(state.measurement.get(), Measurement::Off)).to_string()
                disabled=move || state.sketch.with(Option::is_some) on:click=move |_| {
                state.topology.set(Topology::Select);
                state.measurement.update(|mode| *mode = if matches!(mode, Measurement::Off) { Measurement::Start } else { Measurement::Off });
            }><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 7h18v10H3zM6 7v5m4-5v3m4-3v5m4-5v3"/></svg>{move || if matches!(state.measurement.get(), Measurement::Off) { "Measure distance" } else { "Stop measuring" }}</button>
            <span>{move || state.cursor.get().map(|[x, y]| format!("X {x:.2} · Y {y:.2}"))}</span>
            <span>{move || format!("{:.0}%", state.camera.get().zoom * 100.0)}</span>
            <span class="lf-ruler">{move || state.open.with(|m| m.as_ref().map(|m| {
                let scale = m.map.units_per_pixel;
                let unit = &m.map.unit;
                format!("100 screen px ≈ {:.3} {unit}", 100.0 * scale / state.camera.get().zoom)
            }))}</span>
            <span role="status">{move || match state.measurement.get() {
                Measurement::Off => String::new(),
                Measurement::Start => "Choose the first measurement point.".into(),
                Measurement::End(_) => "Choose the second measurement point.".into(),
                Measurement::Done(a, b) => state.open.with(|m| m.as_ref().map_or(String::new(), |m| {
                    format!("Distance ≈ {:.3} {}", dist(a, b) * m.map.units_per_pixel, m.map.unit)
                })),
            }}</span>
        </div>
    }
}
