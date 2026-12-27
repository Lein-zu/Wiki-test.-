//! Portable Atlas v2. The native editor is the sole writer.
use super::{dist, Part, Point, Raster, Shape};
#[cfg(feature = "storage")]
use super::{label, local_id, stable_id};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap as Table, BTreeSet as Set};
#[cfg(feature = "storage")]
mod edit;
#[cfg(feature = "storage")]
pub mod exchange;
#[cfg(feature = "storage")]
mod format;
pub mod path;
pub mod scene;
#[cfg(feature = "storage")]
mod validate;
pub type Result<T> = std::result::Result<T, String>;
pub const LIMIT: usize = 64 * 1024 * 1024;
macro_rules! record {
 ($name:ident { $($key:ident : $t:ty),* $(,)? }) => {
 #[derive(Clone,Debug,PartialEq,Serialize,Deserialize)]
 #[serde(deny_unknown_fields)]
 pub struct $name { $(pub $key:$t),* }
 }
}
record!(MapV2 {version:u32,id:String,title:String,extent:Raster,unit:String,units_per_pixel:f64,eras:Vec<Sheet>});
record!(Sheet {id:String,name:String,roots:Vec<String>,layers:Table<String,Container>,groups:Table<String,Container>,styles:Table<String,Ink>,vertices:Table<String,Point>,items:Table<String,Item>});
record!(Container{name:String,visible:bool,locked:bool,children:Vec<Child>});
record!(Child {
    kind: String,
    id: String
});
impl Child {
    pub fn new(kind: &str, id: &str) -> Self {
        Self {
            kind: kind.into(),
            id: id.into(),
        }
    }
}
record!(Stop {
    at: f64,
    color: String,
    alpha: f64
});
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Paint {
    None,
    Solid {
        color: String,
    },
    Linear {
        start: Point,
        end: Point,
        stops: Vec<Stop>,
    },
    Radial {
        center: Point,
        radius: f64,
        stops: Vec<Stop>,
    },
    Hatch {
        color: String,
        spacing: f64,
        width: f64,
        degrees: f64,
    },
    Texture {
        asset: String,
        size: Raster,
        period: Point,
    },
}
impl Paint {
    pub fn solid(c: &str) -> Self {
        Self::Solid { color: c.into() }
    }
}
record!(Ink{name:String,fill:Paint,stroke:Paint,fill_alpha:f64,stroke_alpha:f64,width:f64,units:String,dash:Vec<f64>,offset:f64,cap:String,join:String,icon:String,label:bool,font:String,font_size:f64});
impl Default for Ink {
    fn default() -> Self {
        Self {
            name: "Atlas".into(),
            fill: Paint::solid("#54947c"),
            stroke: Paint::solid("#dae9ed"),
            fill_alpha: 0.65,
            stroke_alpha: 1.,
            width: 2.,
            units: "screen".into(),
            dash: vec![],
            offset: 0.,
            cap: "round".into(),
            join: "round".into(),
            icon: "circle".into(),
            label: false,
            font: "sans-serif".into(),
            font_size: 13.,
        }
    }
}
record!(Knot{p:Point,incoming:Option<Point>,outgoing:Option<Point>});
impl Knot {
    pub fn corner(p: Point) -> Self {
        Self {
            p,
            incoming: None,
            outgoing: None,
        }
    }
}
record!(Contour{closed:bool,knots:Vec<Knot>});
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Art {
    Path {
        contours: Vec<Contour>,
        rule: String,
    },
    Text {
        anchor: Point,
        value: String,
        degrees: f64,
    },
    Symbol {
        anchor: Point,
        scale: f64,
        degrees: f64,
    },
    Raster {
        asset: String,
        size: Raster,
        matrix: [f64; 6],
    },
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum Geometry {
    Geo(Shape<String>),
    Art(Art),
}
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    tag = "type",
    content = "value",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum Property {
    Text(String),
    Number(f64),
    Boolean(bool),
    Quantity(Quantity),
}
record!(Quantity {
    amount: f64,
    unit: String
});
record!(Semantic{category:String,article:Option<String>,properties:Table<String,Property>});
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Item {
    pub name: String,
    pub locked: bool,
    pub visible: bool,
    pub opacity: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub style: Option<String>,
    #[serde(deserialize_with = "Deserialize::deserialize")]
    pub semantic: Option<Semantic>,
    pub geometry: Geometry,
}
impl Item {
    pub fn article(&self) -> Option<&str> {
        self.semantic.as_ref()?.article.as_deref()
    }
    pub fn shape(&self) -> Option<&Shape<String>> {
        if let Geometry::Geo(s) = &self.geometry {
            Some(s)
        } else {
            None
        }
    }
    pub fn art(name: String, art: Art, style: Option<String>) -> Self {
        Self {
            name,
            locked: matches!(art, Art::Raster { .. }),
            visible: true,
            opacity: 1.,
            style,
            semantic: None,
            geometry: Geometry::Art(art),
        }
    }
}
impl Container {
    pub fn new(name: String) -> Self {
        Self {
            name,
            visible: true,
            locked: false,
            children: vec![],
        }
    }
}
impl MapV2 {
    pub fn blank(id: String, title: String, extent: Raster) -> Self {
        let layer = "places".to_string();
        Self {
            version: 2,
            id,
            title,
            extent,
            unit: "px".into(),
            units_per_pixel: 1.,
            eras: vec![Sheet {
                id: "present".into(),
                name: "Present".into(),
                roots: vec![layer.clone()],
                layers: Table::from([(layer, Container::new("Places".into()))]),
                groups: Table::new(),
                vertices: Table::new(),
                styles: Table::new(),
                items: Table::new(),
            }],
        }
    }
    pub fn sheet(&self, id: &str) -> Result<&Sheet> {
        self.eras
            .iter()
            .find(|e| e.id == id)
            .ok_or("Unknown era".into())
    }
    pub fn assets(&self) -> Vec<(String, Raster)> {
        let mut refs = vec![];
        for e in &self.eras {
            for i in e.items.values() {
                if let Geometry::Art(Art::Raster { asset, size, .. }) = &i.geometry {
                    refs.push((asset.clone(), *size));
                }
            }
            for s in e.styles.values() {
                if let Paint::Texture { asset, size, .. } = &s.fill {
                    refs.push((asset.clone(), *size));
                }
            }
        }
        refs
    }
}
#[derive(Clone, Debug)]
pub struct Entry<'a> {
    pub id: &'a str,
    pub layers: Vec<&'a str>,
    pub locked: bool,
    pub visible: bool,
}
impl Sheet {
    pub fn order(&self) -> Result<Vec<Entry<'_>>> {
        let mut out = vec![];
        let mut seen = Set::new();
        let mut stack: Vec<_> = self
            .roots
            .iter()
            .rev()
            .map(|r| ("layer", r.as_str(), Vec::<&str>::new(), true, false, 1))
            .collect();
        while let Some((kind, id, mut layers, vis, lock, depth)) = stack.pop() {
            if !seen.insert((kind, id)) || depth > 17 {
                return Err(format!("Duplicate, cyclic or too deep: {kind} {id}"));
            }
            if kind == "item" {
                let item = self.items.get(id).ok_or("Missing item")?;
                out.push(Entry {
                    id,
                    layers,
                    visible: vis && item.visible,
                    locked: lock || item.locked,
                });
                continue;
            }
            if depth > 16 {
                return Err("Container depth exceeds 16".into());
            }
            let c = match kind {
                "layer" => {
                    layers.push(id);
                    self.layers.get(id)
                }
                "group" => self.groups.get(id),
                _ => None,
            }
            .ok_or("Invalid layer or group")?;
            if kind == "group" && c.children.is_empty() {
                return Err("Empty group".into());
            }
            for child in c.children.iter().rev() {
                if kind == "group" && child.kind == "layer" {
                    return Err("Layer inside group".into());
                }
                stack.push((
                    &child.kind,
                    &child.id,
                    layers.clone(),
                    vis && c.visible,
                    lock || c.locked,
                    depth + 1,
                ));
            }
        }
        if seen.len() != self.items.len() + self.layers.len() + self.groups.len() {
            return Err("Unreachable objects".into());
        }
        Ok(out)
    }
}
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case", deny_unknown_fields)]
pub enum Command {
    Settings {
        title: String,
        unit: String,
        units_per_pixel: f64,
    },
    ForkEra {
        name: String,
    },
    Layer {
        parent: Option<String>,
        name: String,
    },
    Container {
        target: Child,
        value: ContainerFields,
    },
    Group {
        items: Vec<String>,
        name: String,
    },
    Ungroup {
        id: String,
    },
    Shift {
        target: Child,
        up: bool,
    },
    Reparent {
        item: String,
        layer: String,
    },
    Create {
        layer: String,
        name: String,
        art: Art,
        ink: Ink,
    },
    Promote {
        item: String,
        semantic: Semantic,
        tolerance: f64,
        share: bool,
    },
    Attributes {
        item: String,
        name: String,
        semantic: Option<Semantic>,
        opacity: f64,
        visible: bool,
        locked: bool,
    },
    Style {
        items: Vec<String>,
        ink: Ink,
        shared: bool,
    },
    MoveVertex {
        id: String,
        point: Point,
    },
    SplitEdge {
        from: String,
        to: String,
        point: Point,
    },
    EraseVertex {
        id: String,
    },
    Path {
        item: String,
        contours: Vec<Contour>,
    },
    Transform {
        items: Vec<String>,
        matrix: [f64; 6],
        detach: bool,
    },
    Duplicate {
        items: Vec<String>,
        successor: bool,
    },
    Remove {
        items: Vec<String>,
    },
    Boolean {
        a: String,
        b: String,
        mode: String,
    },
    Subdivide {
        item: String,
        cutter: Vec<Point>,
    },
}
record!(ContainerFields {
    name: String,
    visible: bool,
    locked: bool
});
pub fn paths(sheet: &Sheet, item: &Item) -> Vec<Contour> {
    let get = |r: &Vec<String>, closed| {
        Contour::line(r.iter().map(|id| sheet.vertices[id]).collect(), closed)
    };
    match &item.geometry {
        Geometry::Art(Art::Path { contours, .. }) => contours.clone(),
        Geometry::Geo(Shape::Line(r)) => vec![get(r, false)],
        Geometry::Geo(Shape::Territory(parts)) => parts
            .iter()
            .flat_map(|Part { outer, holes }| {
                std::iter::once(outer).chain(holes).map(|r| get(r, true))
            })
            .collect(),
        _ => vec![],
    }
}
// UTF-8 byte ranges avoid JS numeric conversion of authoritative coordinates.
record!(Change {
    start: usize,
    removed: usize,
    text: String
});
impl Change {
    pub fn between(a: &str, b: &str) -> Self {
        if std::ptr::eq(a, b) {
            return Self {
                start: 0,
                removed: 0,
                text: String::new(),
            };
        }
        let mut start = a.bytes().zip(b.bytes()).take_while(|(x, y)| x == y).count();
        while !a.is_char_boundary(start) {
            start -= 1
        }
        let mut end = a[start..]
            .bytes()
            .rev()
            .zip(b[start..].bytes().rev())
            .take_while(|(x, y)| x == y)
            .count();
        while !a.is_char_boundary(a.len() - end) {
            end -= 1
        }
        Self {
            start,
            removed: a.len() - end - start,
            text: b[start..b.len() - end].into(),
        }
    }
    pub fn apply(&self, data: &mut String) -> Result<()> {
        let end = self.start.checked_add(self.removed).ok_or("Overflow")?;
        if !data.is_char_boundary(self.start)
            || !data.is_char_boundary(end)
            || data.len() - self.removed + self.text.len() > LIMIT
        {
            return Err("Invalid change range".into());
        }
        data.replace_range(self.start..end, &self.text);
        Ok(())
    }
}
record!(VertexDelta {era:String,id:String,before:Point,after:Point,owners:Vec<String>});
record!(View{vertex:Option<VertexDelta>,map:String,token:String,dirty:bool,conflict:bool,undo:bool,redo:bool,change:Change,created:Vec<String>,notice:String});
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum Request {
    Practice,
    Plan {
        map: String,
        expected: String,
        era: String,
        command: Box<Command>,
    },
    Apply {
        receipt: String,
    },
    New {
        title: String,
        extent: Raster,
    },
    Open {
        map: String,
    },
    Upgrade {
        map: String,
        expected: String,
    },
    Edit {
        map: String,
        expected: String,
        era: String,
        command: Box<Command>,
    },
    History {
        map: String,
        expected: String,
        action_kind: String,
    },
}
/// Symbol templates shared by Canvas and SVG at the same CSS scale.
pub fn symbol(icon: &str, p: Point, r: f64, degrees: f64) -> Contour {
    if icon == "circle" {
        return Contour::ellipse(p, [r, r]);
    }
    let pts = match icon {
        "mountain" => vec![[-1., 1.], [0., -1.], [1., 1.]],
        "tree" => vec![
            [0., -1.],
            [1., 0.6],
            [0.15, 0.6],
            [0.15, 1.],
            [-0.15, 1.],
            [-0.15, 0.6],
            [-1., 0.6],
        ],
        "star" | "port" => (0..10)
            .map(|i| {
                let (s, c) = (i as f64 * std::f64::consts::PI / 5.).sin_cos();
                let k = if i % 2 == 0 {
                    1.
                } else if icon == "star" {
                    0.42
                } else {
                    0.74
                };
                [s * k, -c * k]
            })
            .collect(),
        "diamond" => vec![[0., -1.], [1., 0.], [0., 1.], [-1., 0.]],
        _ => vec![[-1., -1.], [1., -1.], [1., 1.], [-1., 1.]],
    };
    let m = path::transform([0., 0.], p, degrees, [r, r]);
    Contour::line(pts.into_iter().map(|v| path::map(m, v)).collect(), true)
}
pub fn outline(e: &Sheet, item: &Item, zoom: f64) -> Vec<Contour> {
    if let Some(k) = item.style.as_ref() {
        let ink = &e.styles[k];
        let r = 6. / if ink.units == "screen" { zoom } else { 1. };
        match &item.geometry {
            Geometry::Geo(Shape::Marker(v)) => {
                return vec![symbol(&ink.icon, e.vertices[v], r, 0.)]
            }
            Geometry::Art(Art::Symbol {
                anchor,
                scale,
                degrees,
            }) => return vec![symbol(&ink.icon, *anchor, r * scale, *degrees)],
            _ => {}
        }
    }
    paths(e, item)
}
record!(SketchData{origin:String,tool:String,name:String,layer:String,knots:Vec<Knot>});
record!(SketchState{digest:Option<String>,data:Option<SketchData>});
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "action", rename_all = "snake_case", deny_unknown_fields)]
pub enum SketchAction {
    Read,
    Replace {
        previous: Option<String>,
        data: SketchData,
    },
    Clear {
        previous: String,
    },
}
