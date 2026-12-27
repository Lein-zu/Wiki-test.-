use super::*;
use crate::atlas::storage::new_id;
use i_overlay::{
    core::{fill_rule::FillRule, overlay::Overlay, overlay_rule::OverlayRule},
    i_float::int::point::IntPoint,
};
type Poly = Vec<Part<Point>>;
fn classify(mut rings: Vec<Vec<Point>>) -> Result<Poly> {
    if rings.is_empty()
        || rings.len() > 1024
        || rings.iter().any(|r| r.len() < 3)
        || rings.len() * rings.iter().map(Vec::len).sum::<usize>() > 10000000
    {
        return Err("Invalid or excessive rings".into());
    }
    let area = |r: &Vec<Point>| {
        r.iter()
            .zip(r.iter().cycle().skip(1))
            .map(|(a, b)| a[0] * b[1] - b[0] * a[1])
            .sum::<f64>()
            .abs()
    };
    rings.sort_by(|a, b| area(b).total_cmp(&area(a)));
    let mut parts: Poly = vec![];
    for ring in rings {
        let p = ring[0];
        if let Some(parent) = parts.iter_mut().rev().find(|part| {
            path::inside(p, &part.outer) && !part.holes.iter().any(|h| path::inside(p, h))
        }) {
            parent.holes.push(ring)
        } else {
            parts.push(Part {
                outer: ring,
                holes: vec![],
            })
        }
    }
    Ok(parts)
}
fn visit(shape: &mut Shape<String>, mut f: impl FnMut(&mut Vec<String>, bool)) {
    match shape {
        Shape::Marker(_) => {}
        Shape::Line(r) => f(r, false),
        Shape::Territory(parts) => {
            for p in parts {
                f(&mut p.outer, true);
                for h in &mut p.holes {
                    f(h, true)
                }
            }
        }
    }
}
fn remap(shape: &mut Shape<String>, ids: &Table<String, String>) {
    if let Shape::Marker(v) = shape {
        *v = ids[v].clone()
    } else {
        visit(shape, |r, _| {
            for v in r {
                *v = ids[v].clone()
            }
        })
    }
}
impl Sheet {
    fn check_layer(&self, id: &str) -> Result<()> {
        let mut target = Child::new("layer", id);
        for _ in 0..16 {
            let l = self.layers.get(&target.id).ok_or("Unknown layer")?;
            if l.locked || !l.visible {
                return Err("Unlock and show the destination layer first".into());
            }
            if let Some((parent, _)) = self
                .layers
                .iter()
                .find(|(_, l)| l.children.contains(&target))
            {
                target = Child::new("layer", parent)
            } else {
                return Ok(());
            }
        }
        Err("Layer depth exceeded".into())
    }
    fn insert_item(&mut self, layer: &str, i: Item) -> Result<String> {
        self.check_layer(layer)?;
        let id = new_id();
        self.layers
            .get_mut(layer)
            .unwrap()
            .children
            .push(Child::new("item", &id));
        self.items.insert(id.clone(), i);
        Ok(id)
    }
    fn point(&mut self, p: Point) -> String {
        loop {
            let k = new_id()[..16].to_owned();
            if !self.vertices.contains_key(&k) {
                self.vertices.insert(k.clone(), p);
                return k;
            }
        }
    }
    fn territory(&mut self, parts: Poly, share: bool) -> Shape<String> {
        let mut lookup = Table::new();
        if share {
            for (id, &[x, y]) in &self.vertices {
                lookup.insert((x.to_bits(), y.to_bits()), id.clone());
            }
        }
        let mut ring = |r: Vec<Point>| {
            r.into_iter()
                .map(|p| {
                    lookup
                        .get(&(p[0].to_bits(), p[1].to_bits()))
                        .cloned()
                        .unwrap_or_else(|| self.point(p))
                })
                .collect()
        };
        Shape::Territory(
            parts
                .into_iter()
                .map(|p| Part {
                    outer: ring(p.outer),
                    holes: p.holes.into_iter().map(&mut ring).collect(),
                })
                .collect(),
        )
    }
    fn promote(&mut self, key: &str, semantic: Semantic, t: f64, share: bool) -> Result<()> {
        if !(0.0001..=2.).contains(&t) {
            return Err("Choose a source tolerance from 0.0001 to 2".into());
        }
        let art = self
            .items
            .get(key)
            .ok_or("Unknown object")?
            .geometry
            .clone();
        let point = |e: &mut Sheet, p: Point| {
            if share {
                if let Some((v, _)) = e.vertices.iter().find(|(_, q)| **q == p) {
                    return v.clone();
                }
            }
            e.point(p)
        };
        let shape = match art {
            Geometry::Art(Art::Symbol { anchor, .. }) => Shape::Marker(point(self, anchor)),
            Geometry::Art(Art::Path { contours, rule }) => {
                if contours.len() == 1 && !contours[0].closed {
                    let r = contours[0].flatten(t)?;
                    if share && r.len().saturating_mul(self.vertices.len() + r.len()) > 10000000 {
                        return Err("Too many snap candidates".into());
                    }
                    Shape::Line(r.into_iter().map(|p| point(self, p)).collect())
                } else {
                    if contours.iter().any(|c| !c.closed) || rule == "nonzero" && contours.len() > 1
                    {
                        return Err(
                            "Separate open paths or explicitly use even-odd fill before promotion"
                                .into(),
                        );
                    }
                    let mut n = 0;
                    let mut rings = vec![];
                    for c in contours {
                        let r = c.flatten(t)?;
                        n += r.len();
                        if n > 500000 {
                            return Err("Too many generated points".into());
                        }
                        rings.push(r)
                    }
                    self.territory(classify(rings)?, share)
                }
            }
            _ => return Err("Choose a decorative path or symbol".into()),
        };
        let i = self.items.get_mut(key).unwrap();
        i.geometry = Geometry::Geo(shape);
        i.semantic = Some(semantic);
        Ok(())
    }
    fn clip(&mut self, a: &str, b: &str, mode: &str, layer: &str) -> Result<String> {
        let mut originals = Table::new();
        let mut count = 0;
        let mut poly = |id: &str| -> Result<Vec<Vec<IntPoint<i64>>>> {
            let Some(Shape::Territory(parts)) = self.items.get(id).and_then(Item::shape) else {
                return Err("Select two territories".into());
            };
            let mut out = vec![];
            for r in parts
                .iter()
                .flat_map(|p| std::iter::once(&p.outer).chain(&p.holes))
            {
                count += r.len();
                if count > 2048 {
                    return Err(
                        "Overlay limited to 2,048 input points. Simplify explicitly.".into(),
                    );
                }
                let mut ring = vec![];
                for id in r {
                    let p = self.vertices[id];
                    let [x, y] = p.map(|q| (q * 32768.).round() as i64);
                    if originals.insert((x, y), p).is_some_and(|prev| prev != p) {
                        return Err("Overlay grid would merge distinct points".into());
                    }
                    ring.push(IntPoint::new(x, y));
                }
                out.push(ring)
            }
            Ok(out)
        };
        let left = poly(a)?;
        let right = poly(b)?;
        let rule = match mode {
            "union" => OverlayRule::Union,
            "intersection" => OverlayRule::Intersect,
            "subtraction" => OverlayRule::Difference,
            _ => return Err("Unknown boolean operation".into()),
        };
        let result = Overlay::from_subj_and_clip(&left, &right).overlay(rule, FillRule::EvenOdd);
        if result.is_empty() {
            return Err("Empty result. Inputs preserved.".into());
        }
        let mut out = vec![];
        for shape in result {
            let mut rings = shape.into_iter().map(|r| {
                r.into_iter()
                    .map(|p| {
                        originals
                            .get(&(p.x, p.y))
                            .copied()
                            .unwrap_or([p.x as f64 / 32768., p.y as f64 / 32768.])
                    })
                    .collect()
            });
            out.push(Part {
                outer: rings.next().ok_or("Empty polygon")?,
                holes: rings.collect(),
            })
        }
        let mut copy = self.items[a].clone();
        copy.name = mode.to_string();
        copy.semantic.as_mut().unwrap().article = None;
        copy.semantic.as_mut().unwrap().properties.clear();
        copy.geometry = Geometry::Geo(self.territory(out, false));
        self.insert_item(layer, copy)
    }
    fn split(&mut self, from: &str, to: &str, p: Point) -> Result<()> {
        let p = super::super::project(
            *self.vertices.get(from).ok_or("Missing vertex")?,
            *self.vertices.get(to).ok_or("Missing vertex")?,
            p,
        )
        .ok_or("Split inside the edge")?;
        let k = self.point(p);
        let mut found = false;
        for i in self.items.values_mut() {
            if let Geometry::Geo(s) = &mut i.geometry {
                visit(s, |r, closed| {
                    for j in (0..r.len() - usize::from(!closed)).rev() {
                        let (a, b) = (&r[j], &r[(j + 1) % r.len()]);
                        if (a == from && b == to) || (a == to && b == from) {
                            r.insert(j + 1, k.clone());
                            found = true;
                        }
                    }
                })
            }
        }
        if !found {
            return Err("No matching shared edge".into());
        }
        Ok(())
    }
    fn owners_mut(&mut self) -> impl Iterator<Item = &mut Container> {
        self.groups.values_mut().chain(self.layers.values_mut())
    }
    fn parent(&mut self, target: &Child) -> Result<&mut Vec<Child>> {
        self.owners_mut()
            .find(|c| c.children.contains(target))
            .map(|c| &mut c.children)
            .ok_or("Missing parent".into())
    }
    fn prune(&mut self) {
        let used: Set<_> = self
            .items
            .values()
            .filter_map(Item::shape)
            .flat_map(Shape::vertices)
            .collect();
        self.vertices.retain(|k, _| used.contains(k));
        while let Some(k) = self
            .groups
            .iter()
            .find(|(_, g)| g.children.is_empty())
            .map(|(k, _)| k.clone())
        {
            self.groups.remove(&k);
            for p in self.owners_mut() {
                p.children.retain(|c| c.kind != "group" || c.id != k)
            }
        }
    }
}
impl Sheet {
    fn subdivide(&mut self, id: &str, mut cut: Vec<Point>, layer: &str) -> Result<Vec<String>> {
        let item = self.items[id].clone();
        let Some(Shape::Territory(parts)) = item.shape() else {
            return Err("Choose a territory".into());
        };
        if parts.len() != 1
            || cut.len() < 2
            || cut.len() > 4096
            || cut.iter().any(|p| p.iter().any(|x| !x.is_finite()))
        {
            return Err("Cut one connected territory with two or more points".into());
        }
        let part = &parts[0];
        let mut outer: Vec<_> = part.outer.iter().map(|v| self.vertices[v]).collect();
        let end = cut.len() - 1;
        for i in [0, end] {
            let (j, q) = (0..outer.len())
                .map(|k| {
                    (
                        k,
                        path::nearest(outer[k], outer[(k + 1) % outer.len()], cut[i]),
                    )
                })
                .min_by(|a, b| dist(a.1, cut[i]).total_cmp(&dist(b.1, cut[i])))
                .ok_or("Missing ring")?;
            cut[i] = q;
            if !outer.contains(&q) {
                outer.insert(j + 1, q)
            }
        }
        let index = |p| {
            outer
                .iter()
                .position(|v| *v == p)
                .ok_or("Missing cut endpoint")
        };
        let (a, b) = (index(cut[0])?, index(cut[end])?);
        if a == b {
            return Err("Identical cut endpoints".into());
        }
        let mut key = Table::new();
        let mut v = |sheet: &mut Sheet, p: Point| {
            key.entry((p[0].to_bits(), p[1].to_bits()))
                .or_insert_with(|| sheet.point(p))
                .clone()
        };
        let mut created = vec![];
        for (i, j, reverse) in [(a, b, true), (b, a, false)] {
            let mut r: Vec<_> = outer
                .iter()
                .cycle()
                .skip(i)
                .take((j + outer.len() - i) % outer.len() + 1)
                .copied()
                .collect();
            if reverse {
                r.extend(cut[1..end].iter().rev())
            } else {
                r.extend(&cut[1..end])
            }
            let holes = part
                .holes
                .iter()
                .filter(|h| path::inside(self.vertices[&h[0]], &r))
                .map(|h| h.iter().map(|k| self.vertices[k]).collect::<Vec<_>>())
                .collect::<Vec<_>>();
            let shape = Shape::Territory(vec![Part {
                outer: r.into_iter().map(|p| v(self, p)).collect(),
                holes: holes
                    .into_iter()
                    .map(|h| h.into_iter().map(|p| v(self, p)).collect())
                    .collect(),
            }]);
            let mut child = item.clone();
            child.name = format!("District {}", created.len() + 1);
            child.geometry = Geometry::Geo(shape);
            child.semantic = Some(Semantic {
                article: None,
                category: "district".into(),
                properties: Table::new(),
            });
            created.push(self.insert_item(layer, child)?);
        }
        let area = |i: &Item| super::super::measure(i.shape().unwrap(), &self.vertices, 1.).area;
        let total = created.iter().map(|id| area(&self.items[id])).sum::<f64>();
        if (area(&item) - total).abs() > 1e-9_f64.max(area(&item) * 1e-10) {
            return Err("Cut changes total area".into());
        }
        Ok(created)
    }
    fn apply(&mut self, cmd: Command, extent: Raster) -> Result<Vec<String>> {
        // Older v2 files and SVG imports can have controls outside the sheet.
        // Keep those readable. Only constrain newly authored geometry and edits.
        let check_path = |contours: &[Contour]| -> Result<()> {
            for knot in contours.iter().flat_map(|c| &c.knots) {
                if [Some(knot.p), knot.incoming, knot.outgoing]
                    .into_iter()
                    .flatten()
                    .any(|p| !extent.contains(p))
                {
                    return Err("Path or control point outside map bounds".into());
                }
            }
            Ok(())
        };
        let mut created = vec![];
        let rows = self.order()?;
        let locks: Set<String> = rows
            .iter()
            .filter(|r| r.locked)
            .map(|r| r.id.to_string())
            .collect();
        let layers: Table<String, String> = rows
            .iter()
            .map(|r| (r.id.into(), r.layers.last().unwrap().to_string()))
            .collect();
        let layer = |id: &str| {
            layers
                .get(id)
                .map(String::as_str)
                .ok_or_else(|| format!("Unknown item {id}"))
        };
        let selected = |ids: &Vec<String>| -> Result<()> {
            if ids.is_empty()
                || ids.len() > 4096
                || ids.iter().collect::<Set<_>>().len() != ids.len()
                || ids
                    .iter()
                    .any(|k| locks.contains(k) || !layers.contains_key(k))
            {
                return Err("Invalid selection or locked item".into());
            }
            Ok(())
        };
        use Command::*;
        // Pure presentation and path edits cannot orphan shared vertices.
        let prune = matches!(
            &cmd,
            Reparent { .. }
                | Remove { .. }
                | EraseVertex { .. }
                | Transform { detach: true, .. }
                | Promote { .. }
                | Subdivide { .. }
                | Boolean { .. }
        );
        match cmd {
            Layer { parent, name } => {
                let id = new_id();
                if let Some(p) = parent {
                    self.check_layer(&p)?;
                    self.layers
                        .get_mut(&p)
                        .unwrap()
                        .children
                        .push(Child::new("layer", &id))
                } else {
                    self.roots.push(id.clone())
                }
                self.layers.insert(id, super::Container::new(name));
            }
            Container { target, value } => {
                let c = match target.kind.as_str() {
                    "layer" => self.layers.get_mut(&target.id),
                    "group" => self.groups.get_mut(&target.id),
                    _ => None,
                }
                .ok_or("Missing container")?;
                c.name = value.name;
                c.locked = value.locked;
                c.visible = value.visible;
            }
            Shift { target, up } => {
                fn shift<T: PartialEq>(v: &mut [T], t: &T, up: bool) -> Result<()> {
                    let i = v.iter().position(|x| x == t).ok_or("Missing child")?;
                    let j = if up {
                        (i + 1).min(v.len() - 1)
                    } else {
                        i.saturating_sub(1)
                    };
                    v.swap(i, j);
                    Ok(())
                }
                if target.kind == "layer" && self.roots.contains(&target.id) {
                    shift(&mut self.roots, &target.id, up)?
                } else {
                    shift(self.parent(&target)?, &target, up)?
                }
            }
            Group { items, name } => {
                selected(&items)?;
                let id = new_id();
                let mut g = super::Container::new(name);
                let children = self.parent(&Child::new("item", &items[0]))?;
                let members = items.iter().collect::<Set<_>>();
                let mut index = 0;
                let mut kept = 0;
                children.retain(|c| {
                    if c.kind == "item" && members.contains(&c.id) {
                        g.children.push(c.clone());
                        index = kept;
                        false
                    } else {
                        kept += 1;
                        true
                    }
                });
                if g.children.len() != items.len() {
                    return Err("Group siblings only".into());
                }
                children.insert(index, Child::new("group", &id));
                self.groups.insert(id, g);
            }
            Ungroup { id } => {
                let g = self.groups.remove(&id).ok_or("Missing group")?;
                if g.locked {
                    return Err("Group locked".into());
                }
                let c = Child::new("group", &id);
                let children = self.parent(&c)?;
                let i = children.iter().position(|k| k == &c).unwrap();
                children.splice(i..=i, g.children);
            }
            Reparent { item, layer } => {
                self.check_layer(&layer)?;
                let child = Child::new("item", &item);
                self.parent(&child)?.retain(|x| x != &child);
                self.layers.get_mut(&layer).unwrap().children.push(child)
            }
            Create {
                layer,
                name,
                art,
                ink,
            } => {
                if matches!(art, Art::Raster { .. }) {
                    return Err("Use native PNG import".into());
                }
                if let Art::Path { contours, .. } = &art {
                    check_path(contours)?;
                }
                let key = self.style_key(ink);
                created.push(self.insert_item(&layer, Item::art(name, art, Some(key)))?);
            }
            Promote {
                item,
                semantic,
                tolerance,
                share,
            } => self.promote(&item, semantic, tolerance, share)?,
            Attributes {
                item,
                name,
                semantic,
                opacity,
                visible,
                locked,
            } => {
                let i = self.items.get_mut(&item).ok_or("Missing item")?;
                i.name = name;
                i.semantic = semantic;
                i.opacity = opacity;
                i.visible = visible;
                i.locked = locked;
            }
            Style { items, ink, shared } => {
                selected(&items)?;
                if shared {
                    let key = self.items[&items[0]].style.clone().ok_or("No style")?;
                    self.styles.insert(key, ink);
                } else {
                    let key = self.style_key(ink);
                    for id in items {
                        self.items.get_mut(&id).unwrap().style = Some(key.clone())
                    }
                }
            }

            SplitEdge { from, to, point } => self.split(&from, &to, point)?,
            EraseVertex { id } => {
                let mut adjacent = Set::new();
                let mut blocked = false;
                for i in self.items.values_mut() {
                    if let Geometry::Geo(s) = &mut i.geometry {
                        if matches!(s,Shape::Marker(k) if k==&id) {
                            blocked = true
                        }
                        visit(s, |r, closed| {
                            for (j, k) in r.iter().enumerate() {
                                if k == &id {
                                    if !closed && (j == 0 || j + 1 == r.len()) {
                                        blocked = true
                                    }
                                    let mut pair = [
                                        r[(j + r.len() - 1) % r.len()].clone(),
                                        r[(j + 1) % r.len()].clone(),
                                    ];
                                    pair.sort();
                                    adjacent.insert(pair);
                                }
                            }
                            r.retain(|k| k != &id);
                        })
                    }
                }
                if blocked || adjacent.len() != 1 {
                    return Err("Cannot delete an endpoint or junction".into());
                }
            }
            Path { item, contours } => {
                let Geometry::Art(Art::Path { contours: cur, .. }) =
                    &mut self.items.get_mut(&item).ok_or("Missing item")?.geometry
                else {
                    return Err("Choose a path".into());
                };
                check_path(&contours)?;
                *cur = contours;
            }
            Transform {
                items,
                matrix,
                detach,
            } => {
                selected(&items)?;
                path::inverse(matrix)?;
                let mut moved = Set::new();
                let mut ids = Table::new();
                if detach {
                    for id in &items {
                        if let Some(s) = self.items[id].shape().cloned() {
                            for k in s.vertices() {
                                ids.entry(k.clone())
                                    .or_insert_with(|| self.point(self.vertices[k]));
                            }
                        }
                    }
                }
                let apply = |p: &mut Point| *p = path::map(matrix, *p);
                for id in items {
                    let i = self.items.get_mut(&id).unwrap();
                    match &mut i.geometry {
                        Geometry::Geo(s) => {
                            if detach {
                                remap(s, &ids)
                            }
                            for k in s.vertices() {
                                if moved.insert(k.clone()) {
                                    apply(self.vertices.get_mut(k).unwrap())
                                }
                            }
                        }
                        Geometry::Art(Art::Path { contours, .. }) => {
                            for k in contours.iter_mut().flat_map(|c| &mut c.knots) {
                                apply(&mut k.p);
                                for p in [&mut k.incoming, &mut k.outgoing].into_iter().flatten() {
                                    apply(p)
                                }
                            }
                            check_path(contours)?;
                        }
                        Geometry::Art(Art::Raster { matrix: m, .. }) => {
                            *m = path::compose(matrix, *m)
                        }
                        Geometry::Art(art) => {
                            let [a, b, c, d, _, _] = matrix;
                            if (a - d).abs() > 1e-10 || (b + c).abs() > 1e-10 {
                                return Err("Text and symbols need uniform scaling".into());
                            }
                            let factor = a.hypot(b);
                            let angle = b.atan2(a).to_degrees();
                            match art {
                                Art::Symbol {
                                    anchor,
                                    degrees,
                                    scale,
                                } => {
                                    apply(anchor);
                                    *scale *= factor;
                                    *degrees = (*degrees + angle) % 360.
                                }
                                Art::Text {
                                    anchor, degrees, ..
                                } => {
                                    apply(anchor);
                                    *degrees = (*degrees + angle) % 360.;
                                    if (factor - 1.).abs() > 1e-12 {
                                        let mut ink =
                                            self.styles[i.style.as_ref().unwrap()].clone();
                                        ink.font_size *= factor;
                                        let k = new_id();
                                        self.styles.insert(k.clone(), ink);
                                        i.style = Some(k)
                                    }
                                }
                                _ => unreachable!(),
                            }
                        }
                    }
                }
            }
            Duplicate { items, successor } => {
                selected(&items)?;
                let mut ids = Table::new();
                for id in items {
                    let mut i = self.items[&id].clone();
                    if !successor {
                        if let Some(m) = &mut i.semantic {
                            m.article = None
                        }
                    }
                    if let Geometry::Geo(s) = &mut i.geometry {
                        for v in s.vertices() {
                            ids.entry(v.clone())
                                .or_insert_with(|| self.point(self.vertices[v]));
                        }
                        remap(s, &ids)
                    }
                    created.push(self.insert_item(layer(&id)?, i)?);
                }
            }
            Remove { items } => {
                selected(&items)?;
                for id in items {
                    self.items.remove(&id);
                    let c = Child::new("item", &id);
                    self.parent(&c)?.retain(|k| k != &c);
                }
            }
            Boolean { a, b, mode } => {
                selected(&vec![a.clone(), b.clone()])?;
                created.push(self.clip(&a, &b, &mode, layer(&a)?)?)
            }
            Subdivide { item, cutter } => created = self.subdivide(&item, cutter, layer(&item)?)?,
            _ => return Err("Invalid sheet operation".into()),
        }
        if prune {
            self.prune();
        }
        Ok(created)
    }
    pub(crate) fn style_key(&mut self, s: Ink) -> String {
        if let Some((k, _)) = self.styles.iter().find(|(_, x)| **x == s) {
            return k.clone();
        }
        let k = new_id();
        self.styles.insert(k.clone(), s);
        k
    }
}
impl MapV2 {
    pub fn apply(&self, era: &str, cmd: Command) -> Result<(Self, Vec<String>)> {
        let mut next = self.clone();
        let index = self
            .eras
            .iter()
            .position(|e| e.id == era)
            .ok_or("Unknown era")?;
        let mut created = vec![];
        match cmd {
            Command::MoveVertex { id, point } => {
                // The public functional API accepts arbitrary inputs. Check its output in full.
                let e = &mut next.eras[index];
                e.vertex_owners(&id)?;
                *e.vertices.get_mut(&id).ok_or("Missing point")? = point;
            }
            Command::Settings {
                title,
                unit,
                units_per_pixel,
            } => {
                next.title = title;
                next.unit = unit;
                next.units_per_pixel = units_per_pixel;
            }
            Command::ForkEra { name } => {
                let mut sheet = self.eras[index].clone();
                sheet.id = new_id();
                sheet.name = name;
                next.eras.push(sheet)
            }
            cmd => {
                let orig = &self.eras[index];
                let e = &mut next.eras[index];
                created = e.apply(cmd, self.extent)?;
                if orig.items.values().any(|i| i.locked)
                    || orig
                        .layers
                        .values()
                        .chain(orig.groups.values())
                        .any(|c| c.locked)
                {
                    for row in orig.order()?.into_iter().filter(|r| r.locked) {
                        let old = &orig.items[row.id];
                        let mut allowed = old.clone();
                        let new = e.items.get(row.id).ok_or("Locked object")?;
                        if old.locked {
                            allowed.locked = new.locked
                        }
                        if &allowed != new
                            || old.shape().is_some_and(|s| {
                                s.vertices()
                                    .any(|v| orig.vertices.get(v) != e.vertices.get(v))
                            })
                            || old
                                .style
                                .as_ref()
                                .is_some_and(|k| orig.styles.get(k) != e.styles.get(k))
                        {
                            return Err(format!("Locked neighbor: {}", old.name));
                        }
                    }
                }
            }
        }
        next.validate()?;
        Ok((next, created))
    }
}
