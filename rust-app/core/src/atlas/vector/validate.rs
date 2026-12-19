use super::*;
use crate::store::error;
use robust::{orient2d, Coord};
fn color(s: &str) -> bool {
    s.len() == 7 && s.starts_with('#') && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}
fn alpha(a: f64) -> bool {
    (0.0..=1.).contains(&a)
}
fn coord(p: Point) -> bool {
    p.into_iter()
        .all(|v| v == 0. || (1e-100..=131072.).contains(&v.abs()))
}
fn text(t: &str, n: usize) -> bool {
    !t.trim().is_empty() && t.len() <= n && !t.chars().any(char::is_control)
}
fn stops(s: &[Stop]) -> bool {
    (2..=16).contains(&s.len())
        && s[0].at == 0.
        && s[s.len() - 1].at == 1.
        && s.windows(2).all(|w| w[0].at < w[1].at)
        && s.iter().all(|x| color(&x.color) && alpha(x.alpha))
}
impl Ink {
    fn valid(&self, size: Raster) -> bool {
        let basic = |p: &Paint| match p {
            Paint::None => true,
            Paint::Solid { color: c } => color(c),
            _ => false,
        };
        label(&self.name)
            && basic(&self.stroke)
            && alpha(self.fill_alpha)
            && alpha(self.stroke_alpha)
            && (0.0..=256.).contains(&self.width)
            && matches!(self.units.as_str(), "screen" | "map")
            && self.dash.len() <= 32
            && self.dash.len().is_multiple_of(2)
            && self.dash.iter().all(|d| (0.01..=4096.).contains(d))
            && self.offset.abs() <= 65536.
            && matches!(self.cap.as_str(), "butt" | "round" | "square")
            && matches!(self.join.as_str(), "round" | "miter" | "bevel")
            && matches!(
                self.icon.as_str(),
                "circle" | "diamond" | "square" | "star" | "mountain" | "tree" | "port"
            )
            && matches!(self.font.as_str(), "sans-serif" | "serif" | "monospace")
            && (1.0..=512.).contains(&self.font_size)
            && match &self.fill {
                Paint::Linear {
                    start,
                    end,
                    stops: s,
                } => size.contains(*start) && size.contains(*end) && start != end && stops(s),
                Paint::Radial {
                    center,
                    radius,
                    stops: s,
                } => size.contains(*center) && (1e-6..=65536.).contains(radius) && stops(s),
                Paint::Hatch {
                    color: c,
                    spacing,
                    width,
                    degrees,
                } => {
                    color(c)
                        && (0.25..=4096.).contains(spacing)
                        && (0.01..=256.).contains(width)
                        && width <= spacing
                        && degrees.abs() <= 360.
                }
                Paint::Texture {
                    asset,
                    size,
                    period,
                } => {
                    stable_id(asset)
                        && size.valid()
                        && size.width.max(size.height) <= 1024
                        && period.iter().all(|v| (0.25..=32768.).contains(v))
                }
                p => basic(p),
            }
    }
}
fn turn(a: Point, b: Point, c: Point) -> f64 {
    let p = |[x, y]: Point| Coord { x, y };
    orient2d(p(a), p(b), p(c))
}
fn ring_area(r: &[Point]) -> f64 {
    let mut sum = 0.;
    let mut err = 0.;
    for ab in r[1..].windows(2) {
        let v = turn(r[0], ab[0], ab[1]) - err;
        let next = sum + v;
        err = (next - sum) - v;
        sum = next;
    }
    sum / 2.
}
fn rings(s: &Shape<String>, v: &Table<String, Point>, budget: &mut usize) -> Result<()> {
    let pts = |r: &Vec<String>| r.iter().map(|k| v[k]).collect::<Vec<_>>();
    let Shape::Territory(parts) = s else {
        return super::super::geometry::validate(s, v).map_err(String::from);
    };
    if parts.is_empty()
        || parts.len() > 16384
        || parts.iter().map(|p| p.holes.len()).sum::<usize>() > 16384
    {
        return Err("Invalid part or hole count".into());
    }
    let mut edges = vec![];
    let mut all = vec![];
    for p in parts {
        let outer = pts(&p.outer);
        let holes = p.holes.iter().map(pts).collect::<Vec<_>>();
        for r in std::iter::once(&outer).chain(&holes) {
            if r.len() < 3 || ring_area(r).abs() <= 1e-8 {
                return Err("Degenerate ring".into());
            }
            for (i, &a) in r.iter().enumerate() {
                let b = r[(i + 1) % r.len()];
                let c = r[(i + 2) % r.len()];
                if dist(a, b) <= 1e-8
                    || turn(a, b, c) == 0.
                        && (a[0] - b[0]) * (c[0] - b[0]) + (a[1] - b[1]) * (c[1] - b[1]) > 0.
                {
                    return Err("Zero or reversed edge".into());
                }
                edges.push((a[0].min(b[0]), edges.len() - i, i, r.len(), a, b))
            }
        }
        all.push((outer, holes))
    }
    edges.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    for (k, &(_, r, i, n, a, b)) in edges.iter().enumerate() {
        for &(x, s, j, _, c, d) in &edges[k + 1..] {
            if x > a[0].max(b[0]) {
                break;
            }
            *budget = budget.checked_sub(1).ok_or("Geometry budget exceeded")?;
            if (r == s && matches!(i.abs_diff(j), 1) || r == s && i.abs_diff(j) == n - 1)
                || a[1].max(b[1]) < c[1].min(d[1])
                || c[1].max(d[1]) < a[1].min(b[1])
            {
                continue;
            }
            let spans =
                |u: f64, w: f64| u == 0. || w == 0. || u.is_sign_negative() != w.is_sign_negative();
            if spans(turn(a, b, c), turn(a, b, d)) && spans(turn(c, d, a), turn(c, d, b)) {
                return Err(format!("Crossing or touching edges {i}, {j}"));
            }
        }
    }
    let mut inside = |q: Point, r: &[Point]| -> Result<bool> {
        *budget = budget
            .checked_sub(r.len())
            .ok_or("Containment budget exceeded")?;
        Ok(r.iter()
            .zip(r.iter().cycle().skip(1))
            .fold(false, |hit, (&a, &b)| {
                hit ^ ((a[1] > q[1]) != (b[1] > q[1]) && (turn(a, b, q) > 0.) == (b[1] > a[1]))
            }))
    };
    for (i, (o, hs)) in all.iter().enumerate() {
        for (j, h) in hs.iter().enumerate() {
            if !inside(h[0], o)? {
                return Err("Hole outside shell".into());
            }
            for prev in &hs[..j] {
                if inside(prev[0], h)? || inside(h[0], prev)? {
                    return Err("Nested holes".into());
                }
            }
        }
        for (other, oh) in &all[..i] {
            for (q, r, holes) in [(o[0], other, oh), (other[0], o, hs)] {
                if inside(q, r)? {
                    let mut island = false;
                    for h in holes {
                        island |= inside(q, h)?
                    }
                    if !island {
                        return Err("Overlapping parts".into());
                    }
                }
            }
        }
    }
    Ok(())
}
impl MapV2 {
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let raw = std::str::from_utf8(bytes).map_err(error)?;
        let m: Self = crate::metadata_json::limited(raw, LIMIT)?;
        m.validate()?;
        Ok(m)
    }
    pub fn bytes(&self) -> Result<Vec<u8>> {
        self.validate()?;
        self.encode_validated()
    }
    pub(crate) fn encode_validated(&self) -> Result<Vec<u8>> {
        super::format::encode(self)
    }
    pub fn validate(&self) -> Result<()> {
        if self.version != 2
            || !stable_id(&self.id)
            || !label(&self.title)
            || !self.extent.valid()
            || !text(&self.unit, 32)
            || !(1e-12..=1e12).contains(&self.units_per_pixel)
            || !(1..=64).contains(&self.eras.len())
        {
            return Err("Invalid map header".into());
        }
        let mut ids = Set::new();
        let (mut count, mut nodes, mut refs, mut styles, mut groups, mut rasters, mut budget) =
            (0, 0, 0, 0, 0, 0, 10000000);
        let valid = |p: Point| self.extent.contains(p) && coord(p);
        for e in &self.eras {
            count += e.items.len();
            nodes += e.vertices.len();
            styles += e.styles.len();
            groups += e.groups.len();
            if !local_id(&e.id)
                || !ids.insert(&e.id)
                || !label(&e.name)
                || e.roots.is_empty()
                || e.layers.len() > 512
                || count > 50000
                || nodes > 500000
                || styles > 50000
                || groups > 10000
            {
                return Err("Invalid era or map capacity exceeded".into());
            }
            if e.layers
                .iter()
                .chain(&e.groups)
                .any(|(id, c)| !local_id(id) || !label(&c.name) || c.children.len() > 100000)
                || e.vertices.iter().any(|(id, p)| !local_id(id) || !valid(*p))
                || e.styles
                    .iter()
                    .any(|(id, s)| !local_id(id) || !s.valid(self.extent))
            {
                return Err("Invalid layer, style or coordinate".into());
            }
            e.order()?;
            let mut used = std::collections::HashSet::with_capacity(e.vertices.len());
            for (id, i) in &e.items {
                let bad = || format!("Invalid vector item {id}");
                if !local_id(id) || !label(&i.name) || !alpha(i.opacity) {
                    return Err(bad());
                }
                let raster = matches!(i.geometry, Geometry::Art(Art::Raster { .. }));
                if raster != i.style.is_none() || i.semantic.is_some() != i.shape().is_some() {
                    return Err(bad());
                }
                if let Some(key) = &i.style {
                    let ink = e.styles.get(key).ok_or_else(bad)?;
                    if matches!(
                        i.geometry,
                        Geometry::Geo(Shape::Marker(_))
                            | Geometry::Art(Art::Symbol { .. } | Art::Text { .. })
                    ) && !matches!(ink.fill, Paint::Solid { .. } | Paint::None)
                    {
                        return Err(bad());
                    }
                }
                match &i.geometry {
                    Geometry::Geo(s) => {
                        let m = i.semantic.as_ref().ok_or_else(bad)?;
                        if !local_id(&m.category)
                            || m.article.as_ref().is_some_and(|a| !stable_id(a))
                            || m.properties.len() > 64
                            || m.properties.iter().any(|(k, p)| {
                                !local_id(k)
                                    || !match p {
                                        Property::Text(t) => text(t, 1024),
                                        Property::Number(n) => n.abs() <= 1e15,
                                        Property::Boolean(_) => true,
                                        Property::Quantity(q) => {
                                            q.amount.abs() <= 1e15 && text(&q.unit, 32)
                                        }
                                    }
                            })
                        {
                            return Err(bad());
                        }
                        let n = s.vertices().count();
                        refs += n;
                        if n > 500000 || refs > 1000000 {
                            return Err(bad());
                        }
                        for k in s.vertices() {
                            if !e.vertices.contains_key(k) {
                                return Err(bad());
                            }
                            used.insert(k);
                        }
                        rings(s, &e.vertices, &mut budget)
                            .map_err(|reason| format!("{id}: {reason}"))?;
                    }
                    Geometry::Art(a) => match a {
                        Art::Path { contours, rule } => {
                            if !(1..=16384).contains(&contours.len())
                                || !matches!(rule.as_str(), "evenodd" | "nonzero")
                            {
                                return Err(bad());
                            }
                            for c in contours {
                                let k = &c.knots;
                                nodes += k.len();
                                if nodes > 500000
                                    || k.len() < 2
                                    || k.iter().any(|p| {
                                        !valid(p.p)
                                            || [p.incoming, p.outgoing]
                                                .into_iter()
                                                .flatten()
                                                .any(|v| !coord(v))
                                    })
                                    || (!c.closed
                                        && (k[0].incoming.is_some()
                                            || k[k.len() - 1].outgoing.is_some()))
                                    || c.closed
                                        && (k[0].p == k[k.len() - 1].p
                                            || k.len() < 3
                                                && k.iter().all(|n| {
                                                    n.incoming.is_none() && n.outgoing.is_none()
                                                }))
                                    || k.windows(2).any(|w| {
                                        w[0].p == w[1].p
                                            && w[0].outgoing.is_none()
                                            && w[1].incoming.is_none()
                                    })
                                {
                                    return Err(bad());
                                }
                            }
                        }
                        Art::Raster {
                            asset,
                            size,
                            matrix,
                        } => {
                            rasters += 1;
                            path::inverse(*matrix)?;
                            if rasters > 32
                                || !stable_id(asset)
                                || !size.valid()
                                || matrix.iter().any(|v| v.abs() > 131072.)
                            {
                                return Err(bad());
                            }
                        }
                        Art::Text {
                            anchor,
                            value,
                            degrees,
                        } => {
                            if !valid(*anchor) || !text(value, 1024) || degrees.abs() > 360. {
                                return Err(bad());
                            }
                        }
                        Art::Symbol {
                            anchor,
                            scale,
                            degrees,
                        } => {
                            if !valid(*anchor)
                                || !(0.001..=1000.).contains(scale)
                                || degrees.abs() > 360.
                            {
                                return Err(bad());
                            }
                        }
                    },
                }
            }
            if used.len() != e.vertices.len() {
                return Err("Orphan vertices".into());
            }
        }
        if self
            .assets()
            .into_iter()
            .map(|(a, _)| a)
            .collect::<Set<_>>()
            .len()
            > 64
        {
            return Err("Too many assets".into());
        }
        Ok(())
    }
}
impl Sheet {
    pub(super) fn vertex_owners(&self, key: &str) -> Result<Vec<String>> {
        let mut owners = Vec::new();
        for (id, i) in &self.items {
            if i.shape().is_some_and(|s| s.vertices().any(|v| v == key)) {
                if i.locked {
                    return Err(format!("Locked neighbor: {}", i.name));
                }
                owners.push(id.clone());
            }
        }
        if owners.is_empty() {
            return Err("Missing vertex owner".into());
        }
        if self
            .layers
            .values()
            .chain(self.groups.values())
            .any(|c| c.locked)
            && self
                .order()?
                .iter()
                .any(|r| r.locked && owners.binary_search_by(|o| o.as_str().cmp(r.id)).is_ok())
        {
            return Err("Locked layer or group shares this vertex".into());
        }
        Ok(owners)
    }
}
impl MapV2 {
    /// Only called on a verified, private session. Topology and metadata are immutable.
    pub(crate) fn preview_vertex(
        &mut self,
        era: &str,
        id: &str,
        after: Point,
    ) -> Result<VertexDelta> {
        if !coord(after) || !self.extent.contains(after) {
            return Err("Invalid coordinate".into());
        }
        let index = self
            .eras
            .iter()
            .position(|e| e.id == era)
            .ok_or("Unknown era")?;
        let e = &mut self.eras[index];
        let before = *e.vertices.get(id).ok_or("Missing point")?;
        if before == after {
            return Err("Vertex position unchanged".into());
        }
        let owners = e.vertex_owners(id)?;
        *e.vertices.get_mut(id).unwrap() = after;
        let check = (|| {
            let e = &self.eras[index];
            let mut budget = 10_000_000;
            let mut polygon = false;
            for key in &owners {
                let s = e.items[key].shape().unwrap();
                if matches!(s, Shape::Territory(_)) {
                    polygon = true
                } else {
                    rings(s, &e.vertices, &mut budget)?
                }
            }
            // Changing an x extent can change the document-wide sweep budget.
            if polygon {
                for sheet in &self.eras {
                    for i in sheet.items.values() {
                        if let Some(s @ Shape::Territory(_)) = i.shape() {
                            rings(s, &sheet.vertices, &mut budget)?
                        }
                    }
                }
            }
            Ok::<_, String>(())
        })();
        *self.eras[index].vertices.get_mut(id).unwrap() = before;
        check?;
        Ok(VertexDelta {
            era: era.into(),
            id: id.into(),
            before,
            after,
            owners,
        })
    }
}
