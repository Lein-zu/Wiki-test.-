//! Rebuilt only on a document revision. Camera and filter changes reuse the tree.
use super::*;
pub type Bounds = [f64; 4];
fn union(a: Bounds, b: Bounds) -> Bounds {
    [
        a[0].min(b[0]),
        a[1].min(b[1]),
        a[2].max(b[2]),
        a[3].max(b[3]),
    ]
}
fn overlaps(a: Bounds, b: Bounds) -> bool {
    a[0] <= b[2] && a[1] <= b[3] && a[2] >= b[0] && a[3] >= b[1]
}
pub fn bounds(sheet: &Sheet, i: &Item) -> Bounds {
    let mut box_ = [
        f64::INFINITY,
        f64::INFINITY,
        f64::NEG_INFINITY,
        f64::NEG_INFINITY,
    ];
    let mut add = |p: Point| box_ = union(box_, [p[0], p[1], p[0], p[1]]);
    match &i.geometry {
        Geometry::Geo(s) => {
            for id in s.vertices() {
                add(sheet.vertices[id])
            }
        }
        Geometry::Art(Art::Path { contours, .. }) => {
            for k in contours.iter().flat_map(|c| &c.knots) {
                add(k.p);
                for p in [k.incoming, k.outgoing].into_iter().flatten() {
                    add(p)
                }
            }
        }
        Geometry::Art(Art::Raster { size, matrix, .. }) => {
            for x in [0., size.width as f64] {
                for y in [0., size.height as f64] {
                    add(path::map(*matrix, [x, y]))
                }
            }
        }
        Geometry::Art(Art::Text { anchor, .. } | Art::Symbol { anchor, .. }) => add(*anchor),
    }
    box_
}
#[derive(Debug)]
pub struct Row {
    pub id: String,
    pub layers: Vec<String>,
    pub visible: bool,
    pub locked: bool,
    pub bounds: Bounds,
}
#[derive(Debug)]
struct Node {
    bounds: Bounds,
    rows: Vec<usize>,
    children: Option<Box<[Node; 2]>>,
}
impl Node {
    fn build(mut keys: Vec<usize>, rows: &[Row]) -> Self {
        let bounds = keys
            .iter()
            .map(|&i| rows[i].bounds)
            .reduce(union)
            .unwrap_or_default();
        if keys.len() <= 16 {
            return Self {
                bounds,
                rows: keys,
                children: None,
            };
        }
        let axis = usize::from(bounds[2] - bounds[0] < bounds[3] - bounds[1]);
        let center = |i: usize| rows[i].bounds[axis] + rows[i].bounds[axis + 2];
        let half = keys.len() / 2;
        keys.select_nth_unstable_by(half, |&a, &b| {
            center(a).total_cmp(&center(b)).then(a.cmp(&b))
        });
        let right = keys.split_off(half);
        Self {
            bounds,
            rows: vec![],
            children: Some(Box::new([
                Self::build(keys, rows),
                Self::build(right, rows),
            ])),
        }
    }
    fn query(&self, b: Bounds, rows: &[Row], out: &mut Vec<usize>) {
        if !overlaps(self.bounds, b) {
            return;
        }
        if let Some(nodes) = &self.children {
            for n in nodes.iter() {
                n.query(b, rows, out)
            }
        }
        out.extend(
            self.rows
                .iter()
                .copied()
                .filter(|&i| rows[i].visible && overlaps(rows[i].bounds, b)),
        )
    }
}
#[derive(Debug)]
pub struct Index {
    pub rows: Vec<Row>,
    root: Node,
}
impl Index {
    pub fn new(e: &Sheet) -> Result<Self> {
        let rows = e
            .order()?
            .into_iter()
            .map(|r| Row {
                id: r.id.into(),
                layers: r.layers.into_iter().map(String::from).collect(),
                locked: r.locked,
                visible: r.visible,
                bounds: bounds(e, &e.items[r.id]),
            })
            .collect::<Vec<_>>();
        Ok(Self {
            root: Node::build((0..rows.len()).collect(), &rows),
            rows,
        })
    }
    pub fn query(&self, b: Bounds) -> Vec<&Row> {
        let mut ids = vec![];
        self.root.query(b, &self.rows, &mut ids);
        ids.sort_unstable();
        ids.into_iter().map(|i| &self.rows[i]).collect()
    }
}
pub fn ring_hit(r: &[Point], p: Point, radius: f64, closed: bool) -> bool {
    r.iter()
        .zip(r.iter().cycle().skip(1))
        .take(r.len().saturating_sub(usize::from(!closed)))
        .any(|(&a, &b)| dist(p, path::nearest(a, b, p)) <= radius)
}
pub fn hit(sheet: &Sheet, id: &str, p: Point, radius: f64) -> bool {
    hit_test(sheet, id, p, radius, false)
}

/// The editor also lets users grab an unfilled closed outline by its
/// interior. Open strokes still require a stroke hit and holes stay empty.
pub fn pick(sheet: &Sheet, id: &str, p: Point, radius: f64) -> bool {
    hit_test(sheet, id, p, radius, true)
}

fn hit_test(sheet: &Sheet, id: &str, p: Point, radius: f64, select: bool) -> bool {
    let item = &sheet.items[id];
    let pts = |r: &Vec<String>| r.iter().map(|k| sheet.vertices[k]).collect::<Vec<_>>();
    match &item.geometry {
        Geometry::Geo(Shape::Marker(v)) => dist(sheet.vertices[v], p) <= radius,
        Geometry::Geo(Shape::Line(r)) => ring_hit(&pts(r), p, radius, false),
        Geometry::Geo(Shape::Territory(parts)) => parts.iter().any(|part| {
            let outer = pts(&part.outer);
            ring_hit(&outer, p, radius, true)
                || part
                    .holes
                    .iter()
                    .any(|h| ring_hit(&pts(h), p, radius, true))
                || path::inside(p, &outer) && !part.holes.iter().any(|h| path::inside(p, &pts(h)))
        }),
        Geometry::Art(Art::Raster { matrix, size, .. }) => {
            path::inverse(*matrix).is_ok_and(|m| size.contains(path::map(m, p)))
        }
        Geometry::Art(Art::Symbol { anchor, .. } | Art::Text { anchor, .. }) => {
            dist(*anchor, p) <= radius
        }
        Geometry::Art(Art::Path { contours, rule }) => {
            let filled = item
                .style
                .as_ref()
                .is_some_and(|s| !matches!(sheet.styles[s].fill, Paint::None));
            let mut winding = 0_i32;
            for c in contours {
                if let Ok(r) = c.flatten((radius / 32.).max(0.0001)) {
                    if ring_hit(&r, p, radius, c.closed) {
                        return true;
                    }
                    // SVG closes open contours for filling. Count signed half-open crossings.
                    if filled || (select && c.closed) {
                        for (a, b) in r.iter().zip(r.iter().cycle().skip(1)) {
                            if (a[1] > p[1]) != (b[1] > p[1])
                                && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0]
                            {
                                winding += if b[1] > a[1] { 1 } else { -1 };
                            }
                        }
                    }
                }
            }
            if rule == "nonzero" {
                winding != 0
            } else {
                winding % 2 != 0
            }
        }
    }
}
pub fn grid(p: Point, origin: Point, spacing: Point) -> Option<Point> {
    if !spacing.iter().all(|v| v.is_finite() && *v > 0.) {
        return None;
    }
    Some(std::array::from_fn(|i| {
        origin[i] + ((p[i] - origin[i]) / spacing[i]).round() * spacing[i]
    }))
}
// A feature incident on the old point must lie in a leaf containing that
// point. Refit those leaves and their ancestors without changing paint order.
impl Node {
    fn refit(&mut self, sheet: &Sheet, rows: &mut [Row], delta: &VertexDelta) {
        let [x, y] = delta.before;
        if !overlaps(self.bounds, [x, y, x, y]) {
            return;
        }
        if let Some(children) = &mut self.children {
            for child in children.iter_mut() {
                child.refit(sheet, rows, delta)
            }
            self.bounds = union(children[0].bounds, children[1].bounds);
        } else {
            for &idx in &self.rows {
                let row = &mut rows[idx];
                if delta.owners.binary_search(&row.id).is_ok() {
                    row.bounds = bounds(sheet, &sheet.items[&row.id]);
                }
            }
            self.bounds = self
                .rows
                .iter()
                .map(|&n| rows[n].bounds)
                .reduce(union)
                .unwrap_or_default();
        }
    }
}
impl Index {
    /// Requires a native delta against this exact revision and no structural changes.
    pub fn refit_vertex(&mut self, sheet: &Sheet, delta: &VertexDelta) {
        self.root.refit(sheet, &mut self.rows, delta)
    }
}
