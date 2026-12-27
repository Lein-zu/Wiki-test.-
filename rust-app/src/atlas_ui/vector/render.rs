use super::*;
use loreforge_core::atlas::TILE;
use wasm_bindgen::{closure::Closure, JsCast};
use wasm_bindgen_futures::{spawn_local, JsFuture};
use web_sys::{
    CanvasRenderingContext2d as Ctx, CanvasWindingRule as Rule, HtmlCanvasElement, ImageBitmap,
    Path2d, ResizeObserver,
};

type Key = (String, u32, u32, u32);
// Keep one bounded, overscanned surface for dense scenes. Transient ink is
// composited afterward. Never reuse dated or selected content.
struct Surface {
    image: HtmlCanvasElement,
    origin: Point,
    factor: f64,
    labels: bool,
    query: String,
    tiles: u64,
}
#[derive(Default)]
struct Cache {
    surface: Option<Surface>,
    paths: BTreeMap<String, Path2d>,
    tiles: BTreeMap<Key, Option<ImageBitmap>>,
    pending: usize,
    used: BTreeSet<Key>,
}
impl Drop for Cache {
    fn drop(&mut self) {
        for tile in self.tiles.values().flatten() {
            tile.close();
        }
    }
}
#[derive(Clone, Copy)]
struct Frame {
    data: StoredValue<Cache, LocalStorage>,
    tick: RwSignal<u64>,
    a: AtlasState,
}

async fn tile(generation: u32, (asset, z, x, y): Key) -> Option<ImageBitmap> {
    let raw = crate::api::raw(
        "atlas_tile",
        json!({"generation":generation,"asset":asset,"z":z,"x":x,"y":y}),
    )
    .await
    .ok()?;
    let blob = web_sys::Blob::new_with_u8_array_sequence(&js_sys::Array::of1(
        &js_sys::Uint8Array::new(&raw),
    ))
    .ok()?;
    JsFuture::from(window().create_image_bitmap_with_blob(&blob).ok()?)
        .await
        .ok()?
        .dyn_into()
        .ok()
}
impl Frame {
    fn bitmap(self, key: Key) -> Option<ImageBitmap> {
        let mut data = self.data.write_value();
        data.used.insert(key.clone());
        if let Some(t) = data.tiles.get(&key) {
            return t.clone();
        }
        if data.pending >= 6 || data.used.len() > 128 {
            return None;
        }
        if data.tiles.len() >= 128 {
            let old = data
                .tiles
                .keys()
                .find(|k| !data.used.contains(*k))
                .cloned()?;
            if let Some(Some(t)) = data.tiles.remove(&old) {
                t.close()
            }
        }
        data.tiles.insert(key.clone(), None);
        data.pending += 1;
        drop(data);
        let generation = self.a.editor.workspace.with_untracked(|w| w.generation);
        spawn_local(async move {
            let image = tile(generation, key.clone()).await;
            if self.tick.is_disposed() {
                if let Some(image) = image {
                    image.close();
                }
                return;
            }
            if image.is_none() {
                self.a
                    .vector
                    .message
                    .set("Reference tile unavailable · reopen to retry".into())
            }
            self.data.update_value(|c| {
                c.pending -= 1;
                if let Some(t) = c.tiles.get_mut(&key) {
                    if let Some(old) = std::mem::replace(t, image) {
                        old.close();
                    }
                } else if let Some(image) = image {
                    image.close();
                }
            });
            self.tick.update(|n| *n += 1)
        });
        None
    }
    fn raster(self, ctx: &Ctx, cam: Camera, asset: &str, size: Raster, m: [f64; 6]) {
        let Ok(inv) = path::inverse(m) else { return };
        let [a, b, c, d, x, y] = m;
        let scale = cam.zoom * a.hypot(b).max(c.hypot(d));
        let mut z = ((-scale.log2()).floor() as u32).min(size.last_level());
        let pts = [[0., 0.], [cam.w, 0.], [cam.w, cam.h], [0., cam.h]]
            .map(|p| path::map(inv, cam.world(p)));
        let (left, right, top, bottom, step) = loop {
            let step = (1 << z) as f64;
            let bound = |n: usize, size: u32| {
                let s = step * f64::from(TILE);
                let min = pts
                    .iter()
                    .map(|p| p[n])
                    .fold(f64::INFINITY, f64::min)
                    .max(0.);
                let max = pts
                    .iter()
                    .map(|p| p[n])
                    .fold(0_f64, f64::max)
                    .min(size.into());
                ((min / s).floor() as u32, (max / s).ceil() as u32)
            };
            let (l, r) = bound(0, size.width);
            let (t, b) = bound(1, size.height);
            if r.saturating_sub(l) * b.saturating_sub(t) <= 60 || z == size.last_level() {
                break (l, r, t, b, step);
            }
            z += 1;
        };
        let _ = ctx.transform(a, b, c, d, x, y);
        let _ = ctx.scale(step, step);
        for j in top..bottom {
            for i in left..right {
                if let Some(img) = self.bitmap((asset.into(), z, i, j)) {
                    let _ = ctx.draw_image_with_image_bitmap(
                        &img,
                        (i * TILE).into(),
                        (j * TILE).into(),
                    );
                }
            }
        }
    }
    fn paint(self, ctx: &Ctx, p: &Paint) -> Option<()> {
        let (g, stops) = match p {
            Paint::None => return None,
            Paint::Solid { color } => {
                ctx.set_fill_style_str(color);
                return Some(());
            }
            Paint::Linear {
                start: [x, y],
                end: [u, v],
                stops,
            } => (ctx.create_linear_gradient(*x, *y, *u, *v), stops),
            Paint::Radial {
                center: [x, y],
                radius,
                stops,
            } => (
                ctx.create_radial_gradient(*x, *y, 0., *x, *y, *radius)
                    .ok()?,
                stops,
            ),
            _ => {
                let (pattern, mut m) = match p {
                    Paint::Hatch {
                        color,
                        spacing,
                        width,
                        degrees,
                    } => {
                        let canvas = document()
                            .create_element("canvas")
                            .ok()?
                            .dyn_into::<HtmlCanvasElement>()
                            .ok()?;
                        canvas.set_width(64);
                        canvas.set_height(64);
                        let c = context(&canvas)?;
                        c.set_fill_style_str(color);
                        c.fill_rect(0., 0., 64., 64. * width / spacing);
                        (
                            ctx.create_pattern_with_html_canvas_element(&canvas, "repeat")
                                .ok()??,
                            path::transform([0.; 2], [0.; 2], *degrees, [spacing / 64.; 2]),
                        )
                    }
                    Paint::Texture {
                        asset,
                        size,
                        period,
                    } => {
                        let img = self.bitmap((asset.clone(), size.last_level(), 0, 0))?;
                        (
                            ctx.create_pattern_with_image_bitmap(&img, "repeat")
                                .ok()??,
                            [
                                period[0] / f64::from(img.width()),
                                0.,
                                0.,
                                period[1] / f64::from(img.height()),
                                0.,
                                0.,
                            ],
                        )
                    }
                    _ => return None,
                };
                let matrix = web_sys::DomMatrix::new_with_array64(&mut m).ok()?;
                pattern.set_transform(matrix.unchecked_ref());
                ctx.set_fill_style_canvas_pattern(&pattern);
                return Some(());
            }
        };
        for s in stops {
            g.add_color_stop(
                s.at as f32,
                &format!("{}{:02x}", s.color, (s.alpha * 255.).round() as u8),
            )
            .ok()?
        }
        ctx.set_fill_style_canvas_gradient(&g);
        Some(())
    }
    fn draw(self, ctx: &Ctx, e: &Sheet, row: &scene::Row, cam: Camera, selected: bool) {
        let item = &e.items[&row.id];
        ctx.save();
        ctx.set_global_alpha(item.opacity);
        if let Geometry::Art(Art::Raster {
            asset,
            size,
            matrix,
        }) = &item.geometry
        {
            self.raster(ctx, cam, asset, *size, *matrix)
        }
        if let Some(key) = &item.style {
            let s = &e.styles[key];
            let unit = if s.units == "screen" {
                1. / cam.zoom
            } else {
                1.
            };
            ctx.set_font(&format!("{}px {}", s.font_size * unit, s.font));
            if let Geometry::Art(Art::Text {
                anchor,
                value,
                degrees,
            }) = &item.geometry
            {
                let fill = self.paint(ctx, &s.fill).is_some();
                let _ = ctx.translate(anchor[0], anchor[1]);
                let _ = ctx.rotate(degrees.to_radians());
                if fill {
                    ctx.set_global_alpha(item.opacity * s.fill_alpha);
                    let _ = ctx.fill_text(value, 0., 0.);
                }
                if let Paint::Solid { color } = &s.stroke {
                    if s.width > 0. {
                        ctx.set_line_width(s.width * unit);
                        ctx.set_global_alpha(item.opacity * s.stroke_alpha);
                        ctx.set_stroke_style_str(color);
                        let _ = ctx.stroke_text(value, 0., 0.);
                    }
                }
            } else {
                let cacheable = !matches!(
                    item.geometry,
                    Geometry::Geo(Shape::Marker(_)) | Geometry::Art(Art::Symbol { .. })
                );
                let cached = self.data.with_value(|c| c.paths.get(&row.id).cloned());
                let p = cached.unwrap_or_else(|| {
                    let p = trace(&v::outline(e, item, cam.zoom));
                    if cacheable {
                        self.data.update_value(|c| {
                            c.paths.insert(row.id.clone(), p.clone());
                        })
                    }
                    p
                });
                if self.paint(ctx, &s.fill).is_some() {
                    ctx.set_global_alpha(item.opacity * s.fill_alpha);
                    let nonzero = matches!(&item.geometry,Geometry::Art(Art::Path{rule,..}) if rule=="nonzero");
                    ctx.fill_with_path_2d_and_winding(
                        &p,
                        if nonzero {
                            Rule::Nonzero
                        } else {
                            Rule::Evenodd
                        },
                    )
                }
                if let Paint::Solid { color } = &s.stroke {
                    if s.width > 0. {
                        ctx.set_global_alpha(item.opacity * s.stroke_alpha);
                        ctx.set_line_width(s.width * unit);
                        ctx.set_line_cap(&s.cap);
                        ctx.set_line_join(&s.join);
                        ctx.set_miter_limit(4.);
                        if !s.dash.is_empty() {
                            let dash: js_sys::Array = s
                                .dash
                                .iter()
                                .map(|x| wasm_bindgen::JsValue::from(x * unit))
                                .collect();
                            let _ = ctx.set_line_dash(&dash);
                            ctx.set_line_dash_offset(s.offset * unit);
                        }
                        ctx.set_stroke_style_str(color);
                        ctx.stroke_with_path(&p)
                    }
                }
                if s.label && self.a.vector.labels.get() {
                    ctx.set_global_alpha(item.opacity);
                    ctx.set_fill_style_str("#153143");
                    let _ = ctx.fill_text(&item.name, row.bounds[0], row.bounds[1] - 4. / cam.zoom);
                }
            }
        }
        ctx.restore();
        if selected {
            let [x, y, u, w] = row.bounds;
            let k = 1. / cam.zoom;
            ctx.set_line_width(k * 1.5);
            ctx.set_stroke_style_str("#006cb2");
            ctx.stroke_rect(x - 4. * k, y - 4. * k, u - x + 8. * k, w - y + 8. * k);
            if self
                .a
                .vector
                .tool
                .with(|t| matches!(t.as_str(), "Nodes" | "Insert" | "Erase node"))
            {
                for c in v::paths(e, item) {
                    for n in c.knots {
                        handles(ctx, &n, k)
                    }
                }
            }
        }
    }
}
fn trace(contours: &[Contour]) -> Path2d {
    let p = Path2d::new().expect("Canvas paths");
    for c in contours {
        trace_knots(&p, &c.knots, c.closed);
    }
    p
}
fn trace_knots(p: &Path2d, knots: &[Knot], closed: bool) {
    let Some(first) = knots.first() else {
        return;
    };
    p.move_to(first.p[0], first.p[1]);
    let mut prev = first;
    for k in knots.iter().skip(1).chain(closed.then_some(first)) {
        if prev.outgoing.is_some() || k.incoming.is_some() {
            let [x, y] = prev.outgoing.unwrap_or(prev.p);
            let [u, v] = k.incoming.unwrap_or(k.p);
            p.bezier_curve_to(x, y, u, v, k.p[0], k.p[1])
        } else {
            p.line_to(k.p[0], k.p[1])
        }
        prev = k;
    }
    if closed {
        p.close_path()
    }
}
fn handles(c: &Ctx, n: &Knot, k: f64) {
    c.set_fill_style_str("#006cb2");
    for [x, y] in [n.incoming, n.outgoing].into_iter().flatten() {
        c.begin_path();
        c.move_to(n.p[0], n.p[1]);
        c.line_to(x, y);
        c.stroke();
        c.fill_rect(x - 3. * k, y - 3. * k, 6. * k, 6. * k);
    }
    c.fill_rect(n.p[0] - 4. * k, n.p[1] - 4. * k, k * 8., k * 8.);
    c.set_fill_style_str("#ffffff");
    c.fill_rect(n.p[0] - 2. * k, n.p[1] - 2. * k, 4. * k, 4. * k)
}
fn context(el: &HtmlCanvasElement) -> Option<Ctx> {
    el.get_context("2d").ok()??.dyn_into().ok()
}
fn clip_map(ctx: &Ctx, size: Raster) {
    ctx.save();
    ctx.begin_path();
    ctx.rect(0., 0., size.width.into(), size.height.into());
    ctx.clip();
}
fn render(frame: Frame, canvas: &HtmlCanvasElement, d: &Document, e: &Sheet, idx: &scene::Index) {
    let a = frame.a;
    let v = a.vector;
    let cam = a.camera.get();
    let ratio = window().device_pixel_ratio().clamp(1., 2.);
    let (w, h) = (
        (cam.w * ratio).round() as u32,
        (cam.h * ratio).round() as u32,
    );
    if canvas.width() != w || canvas.height() != h {
        canvas.set_width(w);
        canvas.set_height(h)
    }
    let Some(ctx) = context(canvas) else { return };
    let f = cam.zoom * ratio;
    let _ = ctx.set_transform(f, 0., 0., f, -cam.x * f, -cam.y * f);
    ctx.clear_rect(cam.x, cam.y, cam.w / cam.zoom, cam.h / cam.zoom);
    clip_map(&ctx, d.doc.extent);
    ctx.set_fill_style_str("#f8f6ed");
    ctx.fill_rect(
        0.,
        0.,
        d.doc.extent.width.into(),
        d.doc.extent.height.into(),
    );
    let ids: BTreeSet<_> = v.selection.get().into_iter().collect();
    let q = v.query.get().to_lowercase();
    let k = 1. / cam.zoom;
    let border = 192u32;
    let dense = e.items.len() >= 2000
        && frame.data.with_value(|c| c.tiles.is_empty())
        && ids.is_empty()
        && !a.historical()
        && (u64::from(w) + 2 * u64::from(border)) * (u64::from(h) + 2 * u64::from(border))
            <= 4_194_304;
    let labels = v.labels.get();
    let tiles = frame.tick.get();
    let draw = |target: &Ctx, margin: f64| {
        frame.data.update_value(|c| c.used.clear());
        for row in idx.query([
            cam.x - margin,
            cam.y - margin,
            cam.x + cam.w * k + margin,
            cam.y + cam.h * k + margin,
        ]) {
            if tools::eligible(a, d, row) && tools::matches(&e.items[&row.id], &q) {
                frame.draw(target, e, row, cam, ids.contains(&row.id))
            }
        }
    };
    let cached = || {
        if !dense {
            return None;
        }
        let matches = frame.data.with_value(|c| {
            c.surface.as_ref().is_some_and(|s| {
                let x = (cam.x - s.origin[0]) * f;
                let y = (cam.y - s.origin[1]) * f;
                s.factor == f
                    && s.labels == labels
                    && s.query == q
                    && s.tiles == tiles
                    && x >= 0.
                    && y >= 0.
                    && x + f64::from(w) <= f64::from(s.image.width())
                    && y + f64::from(h) <= f64::from(s.image.height())
            })
        });
        if !matches {
            let image = document()
                .create_element("canvas")
                .ok()?
                .dyn_into::<HtmlCanvasElement>()
                .ok()?;
            image.set_width(w + 2 * border);
            image.set_height(h + 2 * border);
            let target = context(&image)?;
            let extra = f64::from(border) / f;
            let origin = [cam.x - extra, cam.y - extra];
            target
                .set_transform(f, 0., 0., f, -origin[0] * f, -origin[1] * f)
                .ok()?;
            draw(&target, 128. * k + extra);
            frame.data.update_value(|c| {
                // Reference tiles depend on the precise camera and arrive asynchronously.
                c.surface = if c.used.is_empty() {
                    Some(Surface {
                        image,
                        origin,
                        factor: f,
                        labels,
                        query: q.clone(),
                        tiles,
                    })
                } else {
                    None
                }
            });
        }
        frame.data.with_value(|c| {
            let s = c.surface.as_ref()?;
            ctx.save();
            let _ = ctx.reset_transform();
            let ok = ctx
                .draw_image_with_html_canvas_element(
                    &s.image,
                    (s.origin[0] - cam.x) * f,
                    (s.origin[1] - cam.y) * f,
                )
                .ok();
            ctx.restore();
            ok
        })
    };
    if cached().is_none() {
        draw(&ctx, 128. * k)
    }
    ctx.restore();
}
fn gesture(a: AtlasState, canvas: &HtmlCanvasElement) {
    let v = a.vector;
    let cam = a.camera.get();
    let ratio = window().device_pixel_ratio().clamp(1., 2.);
    let (w, h) = (
        (cam.w * ratio).round() as u32,
        (cam.h * ratio).round() as u32,
    );
    if canvas.width() != w || canvas.height() != h {
        canvas.set_width(w);
        canvas.set_height(h);
    }
    let Some(ctx) = context(canvas) else { return };
    let k = 1. / cam.zoom;
    let f = cam.zoom * ratio;
    let _ = ctx.reset_transform();
    ctx.clear_rect(0., 0., w.into(), h.into());
    let _ = ctx.set_transform(f, 0., 0., f, -cam.x * f, -cam.y * f);
    let Some(size) = v.saved.with(|s| s.as_ref().map(|d| d.doc.extent)) else {
        return;
    };
    clip_map(&ctx, size);
    ctx.set_stroke_style_str("#0879b4");
    ctx.set_line_width(2. * k);
    v.knots.with(|ks| {
        if !ks.is_empty() {
            let path = Path2d::new().expect("Canvas paths");
            trace_knots(&path, ks, false);
            ctx.stroke_with_path(&path);
            if v.tool.get() != "Pencil" {
                for n in ks {
                    handles(&ctx, n, k)
                }
            }
        }
    });
    if let Some(g) = v.drag.get().filter(|g| !g.pan) {
        let [x, y] = g.start;
        let [u, w] = g.last;
        match v.tool.get().as_str() {
            "Rectangle" | "Select" => ctx.stroke_rect(x, y, u - x, w - y),
            "Ellipse" => ctx.stroke_with_path(&trace(&[Contour::ellipse(
                [(x + u) / 2., (y + w) / 2.],
                [(u - x).abs() / 2., (w - y).abs() / 2.],
            )])),
            _ => {
                ctx.begin_path();
                ctx.move_to(x, y);
                ctx.line_to(u, w);
                ctx.stroke()
            }
        }
    }
    ctx.restore();
}
#[component]
pub(super) fn Board(a: AtlasState) -> impl IntoView {
    let node = NodeRef::<leptos::html::Canvas>::new();
    let overlay = NodeRef::<leptos::html::Canvas>::new();
    Effect::new(move |_| {
        if !a.editor.atlas_active.get() {
            return;
        }
        if let Some(el) = overlay.get() {
            gesture(a, &el)
        }
    });
    let resize = StoredValue::new_local(None::<(ResizeObserver, Closure<dyn FnMut()>)>);
    let frame = Frame {
        a,
        data: StoredValue::new_local(Cache::default()),
        tick: RwSignal::new(0),
    };
    let index = RwSignal::new(None::<(String, String, Arc<scene::Index>)>);
    Effect::new(move |_| {
        let Some(el) = node.get() else { return };
        let cb = Closure::wrap(Box::new(move || {
            let (Some(el), Some(d)) = (node.get_untracked(), a.vector.active()) else {
                return;
            };
            let w = el.client_width() as f64;
            let h = el.client_height() as f64;
            let old = a.camera.get_untracked();
            if w > 0. && h > 0. && (old.w != w || old.h != h) {
                a.camera.update(|c| {
                    let p = c.world([c.w / 2., c.h / 2.]);
                    c.w = w;
                    c.h = h;
                    if c.fitted {
                        c.fit(d.doc.extent)
                    } else {
                        c.center(p, d.doc.extent)
                    }
                })
            }
        }) as Box<dyn FnMut()>);
        if let Ok(obs) = ResizeObserver::new(cb.as_ref().unchecked_ref()) {
            obs.observe(&el);
            resize.set_value(Some((obs, cb)))
        }
    });
    on_cleanup(move || {
        resize.with_value(|r| {
            if let Some((o, _)) = r {
                o.disconnect()
            }
        })
    });
    Effect::new(move |_| {
        let Some(d) = a.vector.active() else { return };
        let era = a.era.get();
        if let Ok(e) = d.doc.sheet(&era) {
            if let (Some(parent), Some(delta)) = (&d.parent, &d.view.vertex) {
                let reused = index.try_update(|cache| {
                    let (key, active, idx) = cache.as_mut()?;
                    if key != parent || *active != era || delta.era != era {
                        return None;
                    }
                    Arc::get_mut(idx)?.refit_vertex(e, delta);
                    frame.data.update_value(|c| {
                        c.surface = None;
                        for id in &delta.owners {
                            c.paths.remove(id);
                        }
                    });
                    key.clone_from(&d.view.token);
                    Some(())
                });
                if reused == Some(Some(())) {
                    return;
                }
            }
            match scene::Index::new(e) {
                Ok(idx) => {
                    frame.data.update_value(|c| {
                        c.paths.clear();
                        c.surface = None;
                    });
                    index.set(Some((d.view.token.clone(), era, Arc::new(idx))))
                }
                Err(m) => a.vector.message.set(m),
            }
        }
    });
    Effect::new(move |_| {
        if !a.editor.atlas_active.get() {
            return;
        }
        frame.tick.track();
        if let (Some(el), Some(d), Some((key, era, idx))) =
            (node.get(), a.vector.active(), index.get())
        {
            if key == d.view.token && era == a.era.get() {
                if let Ok(e) = d.doc.sheet(&era) {
                    render(frame, &el, &d, e, &idx)
                }
            }
        }
    });
    let pointer = move |phase| {
        move |ev| {
            if let (Some(d), Some((key, era, idx))) = (a.vector.active(), index.get_untracked()) {
                if key == d.view.token && era == a.era.get_untracked() {
                    tools::pointer(a, &idx, ev, phase)
                }
            }
        }
    };
    view! {<div class="vector-canvas"><canvas node_ref=node tabindex="0" class="vector-board" aria-label="Vector map. V selects, N edits nodes, P draws, Enter finishes, Escape cancels."
    on:pointerdown=pointer("down") on:pointermove=pointer("move") on:pointerup=pointer("up") on:pointercancel=pointer("cancel") on:lostpointercapture=pointer("cancel")
    on:keydown=move|ev|tools::shortcut(a,ev) on:keyup=move|ev|if ev.key()==" "{a.vector.space.set(false)}
    on:blur=move|_|a.vector.abort_drag()
    on:wheel=move|ev|{ev.prevent_default();a.zoom_vector((-ev.delta_y()*0.002).clamp(-1.,1.).exp(),Some([ev.offset_x().into(),ev.offset_y().into()]))}
    ></canvas><canvas node_ref=overlay aria-hidden="true" class="vector-gesture"></canvas></div>}
}
