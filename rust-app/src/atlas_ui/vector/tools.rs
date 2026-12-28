use super::*;
use wasm_bindgen::JsCast;
pub(super) const TOOLS: [&str; 15] = [
    "Select",
    "Pan",
    "Nodes",
    "Insert",
    "Erase node",
    "Pen",
    "Bézier",
    "Pencil",
    "Polygon",
    "Rectangle",
    "Ellipse",
    "Symbol",
    "Text",
    "Cut",
    "Measure",
];
#[derive(Clone, Copy)]
pub(super) struct Drag {
    pub start: Point,
    pub last: Point,
    id: i32,
    pub pan: bool,
    pub moving: bool,
    // Screen coordinates keep panning independent of the changing camera.
    screen: Point,
    limits: scene::Bounds,
}
fn clamp(p: Point, [left, top, right, bottom]: scene::Bounds) -> Point {
    [p[0].clamp(left, right), p[1].clamp(top, bottom)]
}

fn extent_bounds(size: Raster) -> scene::Bounds {
    [0., 0., size.width.into(), size.height.into()]
}

// Compute this once at capture, not on every move. Limit a rigid translation
// as a unit, including control points, instead of squashing individual nodes.
fn movement_limits(e: &Sheet, ids: &[String], start: Point, size: Raster) -> scene::Bounds {
    let mut range = extent_bounds(size);
    for item in ids.iter().filter_map(|id| e.items.get(id)) {
        let b = scene::bounds(e, item);
        for j in 0..2 {
            range[j] = range[j].max(start[j] - b[j].max(0.));
            range[j + 2] =
                range[j + 2].min(start[j] + (extent_bounds(size)[j + 2] - b[j + 2]).max(0.));
        }
    }
    range
}

impl State {
    pub(super) fn abort_drag(self) {
        if let Some(g) = self.drag.get_untracked() {
            self.drag.set(None);
            if !g.pan && self.tool.get_untracked() == "Pencil" {
                self.knots.set(vec![]);
            }
        }
        self.space.set(false);
    }
}

pub(super) fn eligible(a: AtlasState, d: &Document, row: &scene::Row) -> bool {
    row.visible
        && a.history.with(|h| {
            if h.inactive.is_empty() {
                return true;
            }
            let map = &d.doc.id;
            let era = a.era.get();
            !h.inactive.contains(&AtlasTarget::Era {
                map: map.clone(),
                era: era.clone(),
            }) && !h.inactive.contains(&AtlasTarget::Feature {
                map: map.clone(),
                era: era.clone(),
                feature: row.id.clone(),
            }) && !row.layers.iter().any(|layer| {
                h.inactive.contains(&AtlasTarget::Layer {
                    map: map.clone(),
                    era: era.clone(),
                    layer: layer.clone(),
                })
            })
        })
}
pub(super) fn matches(i: &Item, q: &str) -> bool {
    q.is_empty()
        || i.name.to_lowercase().contains(q)
        || i.semantic
            .as_ref()
            .is_some_and(|s| s.category.to_lowercase().contains(q))
}
fn edges(c: &Contour) -> impl Iterator<Item = (usize, Point, Point)> + '_ {
    c.knots
        .iter()
        .zip(c.knots.iter().cycle().skip(1))
        .take(c.knots.len().saturating_sub(usize::from(!c.closed)))
        .enumerate()
        .map(|(n, (a, b))| (n, a.p, b.p))
}
fn snap(v: State, e: &Sheet, rows: &[&scene::Row], p: Point, r: f64) -> Point {
    let mut best = (r, p);
    let mut consider = |pt| {
        let x = dist(pt, p);
        if x < best.0 {
            best = (x, pt)
        }
    };
    let spacing = v.grid.get_untracked();
    if let Some(pt) = scene::grid(p, [0.; 2], [spacing; 2]) {
        consider(pt)
    }
    if v.snap.get_untracked() {
        for row in rows {
            let i = &e.items[&row.id];
            match &i.geometry {
                Geometry::Geo(Shape::Marker(id)) => consider(e.vertices[id]),
                Geometry::Art(Art::Symbol { anchor, .. } | Art::Text { anchor, .. }) => {
                    consider(*anchor)
                }
                _ => {
                    for c in v::paths(e, i) {
                        for k in &c.knots {
                            consider(k.p)
                        }
                        for (n, x, y) in edges(&c) {
                            if c.knots[n].outgoing.is_none()
                                && c.knots[(n + 1) % c.knots.len()].incoming.is_none()
                            {
                                consider(path::nearest(x, y, p))
                            }
                        }
                    }
                }
            }
        }
    }
    best.1
}
fn node(
    e: &Sheet,
    id: String,
    mode: &str,
    p: Point,
    q: Point,
    r: f64,
    size: Raster,
) -> Result<Cmd, String> {
    let i = e.items.get(&id).ok_or("Select a path first")?;
    let mut contours = v::paths(e, i);
    let ids: Vec<_> = i.shape().into_iter().flat_map(Shape::vertices).collect();
    if let Some(Shape::Marker(k)) = i.shape() {
        if mode == "Nodes" && dist(e.vertices[k], p) <= r {
            return Ok(Cmd::MoveVertex {
                id: k.clone(),
                point: q,
            });
        }
        return Err("Drag the marker with Nodes".into());
    }
    let mut min = r;
    let mut found = None;
    let mut offset = 0;
    for (ci, c) in contours.iter().enumerate() {
        if mode == "Insert" {
            for (n, x, y) in edges(c) {
                let a = &c.knots[n];
                let b = &c.knots[(n + 1) % c.knots.len()];
                let steps = if a.outgoing.is_some() || b.incoming.is_some() {
                    64
                } else {
                    1
                };
                let mut prev = x;
                for j in 1..=steps {
                    let t = j as f64 / steps as f64;
                    let f = |a, b| path::interpolate(a, b, t);
                    let u = a.outgoing.unwrap_or(x);
                    let w = b.incoming.unwrap_or(y);
                    let next = f(f(f(x, u), f(u, w)), f(f(u, w), f(w, y)));
                    let point = path::nearest(prev, next, p);
                    let d = dist(point, p);
                    if d < min {
                        min = d;
                        let fract = dist(prev, point) / dist(prev, next).max(1e-12);
                        let t = if steps == 1 {
                            fract
                        } else {
                            (j as f64 - 1. + fract) / steps as f64
                        };
                        found = Some((ci, n, offset, 0, t, point))
                    }
                    prev = next;
                }
            }
        } else {
            for (n, k) in c.knots.iter().enumerate() {
                for (h, pt) in [Some(k.p), k.incoming, k.outgoing].into_iter().enumerate() {
                    if let Some(pt) = pt {
                        let d = dist(p, pt);
                        if d < min {
                            min = d;
                            found = Some((ci, n, offset, h, 0., pt))
                        }
                    }
                }
            }
        }
        offset += c.knots.len();
    }
    let (ci, n, o, h, t, pt) = found.ok_or("Pick a node or edge of the selected path")?;
    let c = &mut contours[ci];
    if !ids.is_empty() {
        let id = ids[o + n].clone();
        return Ok(match mode {
            "Insert" => Cmd::SplitEdge {
                from: id,
                to: ids[o + (n + 1) % c.knots.len()].clone(),
                point: pt,
            },
            "Erase node" => Cmd::EraseVertex { id },
            _ => Cmd::MoveVertex { id, point: q },
        });
    }
    match mode {
        "Insert" => c.insert(n, t)?,
        "Erase node" => {
            c.knots.remove(n);
            if !c.closed && !c.knots.is_empty() {
                c.knots[0].incoming = None;
                c.knots.last_mut().unwrap().outgoing = None;
            }
        }
        _ => {
            let k = &mut c.knots[n];
            match h {
                1 => k.incoming = Some(q),
                2 => k.outgoing = Some(q),
                _ => {
                    for a in [&mut k.incoming, &mut k.outgoing].into_iter().flatten() {
                        for j in 0..2 {
                            a[j] += q[j] - k.p[j]
                        }
                        *a = clamp(*a, extent_bounds(size));
                    }
                    k.p = q
                }
            }
        }
    }
    Ok(Cmd::Path { item: id, contours })
}
impl AtlasState {
    pub(super) fn zoom_vector(self, f: f64, p: Option<Point>) {
        if self.vector.drag.with_untracked(Option::is_some) {
            return;
        }
        if let Some(d) = self.vector.active() {
            self.camera.update(|c| {
                if f == 0. {
                    c.fit(d.doc.extent)
                } else {
                    c.zoom_at(f, p.unwrap_or([c.w / 2., c.h / 2.]), d.doc.extent)
                }
            })
        }
    }
    fn draw(self, art: Art) {
        let v = self.vector;
        let mut ink = v.ink.get_untracked();
        if matches!(&art,Art::Path{contours,..} if !contours[0].closed) {
            ink.fill = Paint::None
        }
        self.command(Cmd::Create {
            layer: self.filter_layer.get_untracked(),
            name: v.name.get_untracked(),
            ink,
            art,
        })
    }
    pub(super) fn finish(self, close: bool, append: bool) {
        let v = self.vector;
        let mode = v.tool.get_untracked();
        let closed = close || mode == "Polygon";
        let mut knots = v.knots.get_untracked();
        let item = self.selected.get_untracked();
        if knots.len() < if closed { 3 } else { 2 } {
            v.message.set("Add more points".into());
            return;
        }
        if mode == "Cut" {
            self.command(Cmd::Subdivide {
                item,
                cutter: knots.into_iter().map(|k| k.p).collect(),
            });
            return;
        }
        if !closed {
            knots.last_mut().unwrap().outgoing = None;
        }
        let c = Contour { knots, closed };
        if append {
            if let Some(d) = v.active() {
                if let Ok(e) = d.doc.sheet(&self.era.get_untracked()) {
                    if let Some(Item {
                        geometry: Geometry::Art(Art::Path { contours, .. }),
                        ..
                    }) = e.items.get(&item)
                    {
                        let mut contours = contours.clone();
                        contours.push(c);
                        self.command(Cmd::Path { item, contours });
                        return;
                    }
                }
            }
            v.message
                .set("Select a decorative path before drawing this ring".into());
        } else {
            self.draw(Art::Path {
                contours: vec![c],
                rule: "evenodd".into(),
            })
        }
    }
}
pub(super) fn pointer(a: AtlasState, idx: &scene::Index, ev: web_sys::PointerEvent, phase: &str) {
    let v = a.vector;
    if phase != "down"
        && !v
            .drag
            .with_untracked(|drag| drag.is_some_and(|g| g.id == ev.pointer_id()))
    {
        return;
    }
    let Some(d) = v.active() else { return };
    let Ok(e) = d.doc.sheet(&a.era.get_untracked()) else {
        return;
    };
    let cam = a.camera.get_untracked();
    let Some(el) = ev
        .target()
        .and_then(|t| t.dyn_into::<web_sys::HtmlCanvasElement>().ok())
    else {
        return;
    };
    let bounds = el.get_bounding_client_rect();
    if bounds.width() <= 0. || bounds.height() <= 0. {
        v.abort_drag();
        return;
    }
    let screen = [
        (ev.client_x() as f64 - bounds.left()) * cam.w / bounds.width(),
        (ev.client_y() as f64 - bounds.top()) * cam.h / bounds.height(),
    ];
    let raw = cam.world(screen);
    let size = d.doc.extent;
    let limits = extent_bounds(size);
    // A captured pointer can leave the viewport even when the map is zoomed in.
    let p = clamp(
        cam.world([screen[0].clamp(0., cam.w), screen[1].clamp(0., cam.h)]),
        limits,
    );
    let r = 8. / cam.zoom;
    let mode = v.tool.get_untracked();
    let edit = v.ready.get_untracked()
        && !a.historical()
        && !a.editor.busy.get_untracked()
        && v.preview.with_untracked(Option::is_none)
        && v.offer.with_untracked(Option::is_none);
    let query = v.query.get_untracked().to_lowercase();
    let visible = |row: &&scene::Row| eligible(a, &d, row) && matches(&e.items[&row.id], &query);
    let near = || {
        idx.query([p[0] - r, p[1] - r, p[0] + r, p[1] + r])
            .into_iter()
            .filter(visible)
            .collect::<Vec<_>>()
    };
    let pos = || {
        clamp(
            {
                if ev.ctrl_key() {
                    p
                } else if !v.snap.get_untracked() {
                    snap(v, e, &[], p, r)
                } else {
                    let mut rows = near();
                    if mode == "Nodes" {
                        let selected = a.selected.get_untracked();
                        rows.retain(|row| row.id != selected);
                    }
                    snap(v, e, &rows, p, r)
                }
            },
            limits,
        )
    };
    if phase == "down" {
        let mut ids = v.selection.get_untracked();
        if ev.button() > 1 || !ev.is_primary() || v.drag.with_untracked(Option::is_some) {
            return;
        }
        let pan = ev.button() == 1
            || v.space.get_untracked()
            || mode == "Pan"
            || v.preview.with_untracked(Option::is_some)
            || !edit && mode != "Select";
        if !pan
            && (!size.contains(raw)
                || screen[0] < 0.
                || screen[1] < 0.
                || screen[0] > cam.w
                || screen[1] > cam.h)
        {
            return;
        }
        ev.prevent_default();
        let _ = el.focus();
        let _ = el.set_pointer_capture(ev.pointer_id());
        let mut moving = false;
        if !pan && mode == "Select" {
            let hits: Vec<_> = near()
                .into_iter()
                .rev()
                .filter(|x| scene::pick(e, &x.id, p, r))
                .map(|x| x.id.clone())
                .collect();
            if !hits.is_empty() {
                let n = if ev.alt_key() {
                    hits.iter()
                        .position(|id| Some(id) == ids.first())
                        .map_or(0, |i| (i + 1) % hits.len())
                } else {
                    0
                };
                let id = &hits[n];
                if ev.shift_key() {
                    if ids.contains(id) {
                        ids.retain(|x| x != id)
                    } else {
                        ids.push(id.clone())
                    }
                } else if !ids.contains(id) || ev.alt_key() {
                    ids = vec![id.clone()]
                }
                moving = edit && !ev.shift_key();
            } else if !ev.shift_key() {
                ids.clear()
            }
            v.select(ids.clone(), a)
        } else if !pan
            && ids.is_empty()
            && matches!(mode.as_str(), "Nodes" | "Insert" | "Erase node")
        {
            // With no target, pick a path directly. Once selected, keep the
            // explicit target even under an overlapping stroke or shared edge.
            if let Some(row) = near().into_iter().rev().find(|row| {
                !row.locked
                    && matches!(
                        e.items[&row.id].geometry,
                        Geometry::Geo(_) | Geometry::Art(Art::Path { .. })
                    )
                    && scene::pick(e, &row.id, p, r)
            }) {
                v.select(vec![row.id.clone()], a)
            }
        }
        let start = if pan || matches!(mode.as_str(), "Select" | "Nodes" | "Insert" | "Erase node")
        {
            p
        } else {
            pos()
        };
        if !pan && mode == "Pencil" {
            if !v.knots.with_untracked(Vec::is_empty) {
                return;
            }
            v.undone.set(vec![]);
            v.knots.set(vec![Knot::corner(start)])
        }
        v.drag.set(Some(Drag {
            start,
            last: start,
            id: ev.pointer_id(),
            pan,
            moving,
            screen,
            limits: if moving {
                movement_limits(e, &ids, start, size)
            } else {
                limits
            },
        }));
        return;
    }
    let Some(mut drag) = v.drag.get_untracked() else {
        return;
    };
    if phase == "cancel" {
        v.abort_drag();
        return;
    }
    let p = clamp(p, drag.limits);
    if phase == "move" {
        if drag.pan {
            a.camera
                .update(|c| c.pan(screen[0] - drag.screen[0], screen[1] - drag.screen[1], size));
            drag.screen = screen;
            v.drag.set(Some(drag));
        } else {
            if mode == "Pencil"
                && v.knots
                    .with_untracked(|ks| ks.last().is_none_or(|k| dist(p, k.p) * cam.zoom > 1.5))
            {
                v.knots.update(|ks| {
                    if ks.len() < 50000 {
                        ks.push(Knot::corner(p))
                    }
                })
            }
            drag.last = p;
            v.drag.set(Some(drag))
        }
        return;
    }
    v.drag.set(None);
    if drag.pan || !edit {
        return;
    }
    let mut ids = v.selection.get_untracked();
    let x = drag.start;
    let y = if drag.moving { p } else { pos() };
    let far = dist(x, p) * cam.zoom > 4.;
    match mode.as_str() {
        "Select" if far && drag.moving => a.command(Cmd::Transform {
            items: ids,
            matrix: path::transform(x, [p[0] - x[0], p[1] - x[1]], 0., [1.; 2]),
            detach: ev.alt_key(),
        }),
        "Select" if far => {
            for row in idx
                .query([
                    x[0].min(p[0]),
                    x[1].min(p[1]),
                    x[0].max(p[0]),
                    x[1].max(p[1]),
                ])
                .into_iter()
                .filter(visible)
                .take(4096)
            {
                if !ids.contains(&row.id) {
                    ids.push(row.id.clone())
                }
            }
            v.select(ids, a)
        }
        "Nodes" if x == p => {}
        "Nodes" | "Insert" | "Erase node" => {
            match node(e, a.selected.get_untracked(), &mode, x, y, r, size) {
                Ok(cmd) => a.command(cmd),
                Err(m) => v.message.set(m),
            }
        }
        "Measure" => v.message.set(format!(
            "{:.3} {}",
            dist(x, y) * d.doc.units_per_pixel,
            d.doc.unit
        )),
        "Symbol" => a.draw(Art::Symbol {
            anchor: x,
            scale: 1.,
            degrees: 0.,
        }),
        "Text" => a.draw(Art::Text {
            anchor: x,
            value: v.name.get_untracked(),
            degrees: 0.,
        }),
        "Rectangle" | "Ellipse" if far && x[0] != y[0] && x[1] != y[1] => {
            let c = if mode == "Rectangle" {
                Contour::line(vec![x, [y[0], x[1]], y, [x[0], y[1]]], true)
            } else {
                Contour::ellipse(
                    path::interpolate(x, y, 0.5),
                    [(x[0] - y[0]).abs() / 2., (x[1] - y[1]).abs() / 2.],
                )
            };
            a.draw(Art::Path {
                contours: vec![c],
                rule: "evenodd".into(),
            })
        }
        "Pencil" => {
            let mut pts = v
                .knots
                .with_untracked(|ks| ks.iter().map(|k| k.p).collect::<Vec<_>>());
            if pts.last() != Some(&y) {
                pts.push(y);
            }
            if pts.len() < 2 {
                v.knots.set(vec![]);
                return;
            }
            v.knots
                .set(Contour::line(path::simplify(&pts, 0.65 / cam.zoom), false).knots);
            a.finish(false, false)
        }
        "Pen" | "Polygon" | "Bézier" | "Cut" => v.knots.update(|ks| {
            if ks.len() >= 50_000 || ks.last().is_some_and(|k| k.p == x) {
                return;
            }
            v.undone.set(vec![]);
            let mut k = Knot::corner(x);
            if mode == "Bézier" && far {
                k.outgoing = Some(p);
                if !ks.is_empty() {
                    k.incoming = Some(clamp([2. * x[0] - p[0], 2. * x[1] - p[1]], limits))
                }
            }
            ks.push(k)
        }),
        _ => {}
    }
}
pub(super) fn shortcut(a: AtlasState, ev: web_sys::KeyboardEvent) {
    let v = a.vector;
    let key = ev.key().to_lowercase();
    let cmd = ev.ctrl_key() || ev.meta_key();
    if !v.ready.get_untracked()
        || ev.is_composing()
        || ev.default_prevented()
        || ev.alt_key()
        || (cmd && !matches!(key.as_str(), "z" | "y" | "s" | "d" | "g"))
    {
        return;
    }
    let ids = v.selection.get_untracked();
    match key.as_str() {
        " " => v.space.set(true),
        "escape" if a.editor.busy.get_untracked() => return,
        "escape" if v.drag.with_untracked(Option::is_some) => v.abort_drag(),
        _ if v.drag.with_untracked(Option::is_some) => return,
        "escape" if v.preview.with_untracked(Option::is_some) => v.preview.set(None),
        "escape" => v.cancel(),
        "0" => a.zoom_vector(0., None),
        "+" | "=" => a.zoom_vector(1.25, None),
        "-" => a.zoom_vector(0.8, None),
        _ if a.historical()
            || a.editor.busy.get_untracked()
            || v.preview.with_untracked(Option::is_some)
            || v.offer.with_untracked(Option::is_some) =>
        {
            return
        }
        "z" if cmd => a.history_vector(if ev.shift_key() { "redo" } else { "undo" }),
        "y" if cmd => a.history_vector("redo"),
        "s" if cmd => a.history_vector("save"),
        "d" if cmd => a.command(Cmd::Duplicate {
            items: ids,
            successor: false,
        }),
        "g" if cmd => a.command(Cmd::Group {
            items: ids,
            name: v.name.get_untracked(),
        }),
        "delete" => a.command(Cmd::Remove { items: ids }),
        "enter" => a.finish(ev.shift_key(), false),
        "backspace" => {
            v.step_point(false);
        }
        "v" => v.mode("Select"),
        "n" => v.mode("Nodes"),
        "p" => v.mode("Pen"),
        "b" => v.mode("Bézier"),
        "m" => v.mode("Measure"),
        "f" => v.focus.update(|f| *f = !*f),
        "arrowleft" | "arrowright" | "arrowup" | "arrowdown" => {
            let k = if ev.shift_key() { 10. } else { 1. };
            let delta = match key.as_str() {
                "arrowleft" => [-k, 0.],
                "arrowright" => [k, 0.],
                "arrowup" => [0., -k],
                _ => [0., k],
            };
            if ids.is_empty() {
                if let Some(d) = v.active() {
                    a.camera
                        .update(|c| c.pan(-32. * delta[0], -32. * delta[1], d.doc.extent))
                }
            } else {
                a.command(Cmd::Transform {
                    items: ids,
                    matrix: path::transform([0.; 2], delta, 0., [1.; 2]),
                    detach: false,
                })
            }
        }
        _ => return,
    }
    ev.prevent_default();
    ev.stop_propagation()
}
