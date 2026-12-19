use std::collections::{BTreeMap, BTreeSet};

use serde::{Deserialize, Serialize};

#[cfg(feature = "storage")]
pub mod document;
mod geometry;
pub mod vector;
pub use geometry::{dist, measure, project, Metrics};

#[cfg(feature = "storage")]
pub(crate) mod raster;
#[cfg(feature = "storage")]
pub(crate) mod storage;

pub const TILE: u32 = 256;
pub const MAX_AXIS: u32 = 32_768;
pub const MAX_PIXELS: u64 = 268_435_456;
pub const MAX_MAP_BYTES: usize = 4 * 1024 * 1024;
const MAX_VERTICES: usize = 100_000;
const MAX_FEATURES: usize = 20_000;
const MAX_SHAPE_POINTS: usize = 1024;

pub type Point = [f64; 2];

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct MapDoc {
    pub version: u32,
    pub id: String,
    pub title: String,
    pub asset: String,
    pub raster: Raster,
    pub unit: String,
    pub units_per_pixel: f64,
    pub eras: Vec<Era>,
    pub next_era: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Raster {
    pub width: u32,
    pub height: u32,
}

impl Raster {
    pub fn valid(self) -> bool {
        self.width > 0
            && self.height > 0
            && self.width.max(self.height) <= MAX_AXIS
            && u64::from(self.width) * u64::from(self.height) <= MAX_PIXELS
    }

    pub fn level(self, level: u32) -> Self {
        let step = 1 << level.min(MAX_AXIS.ilog2());
        Self {
            width: self.width.div_ceil(step),
            height: self.height.div_ceil(step),
        }
    }

    pub fn last_level(self) -> u32 {
        self.width
            .max(self.height)
            .div_ceil(TILE)
            .max(1)
            .next_power_of_two()
            .ilog2()
    }

    pub fn tile(self, level: u32, x: u32, y: u32) -> Option<(u32, u32)> {
        if level > self.last_level() {
            return None;
        }
        let image = self.level(level);
        let left = x.checked_mul(TILE)?;
        let top = y.checked_mul(TILE)?;
        (left < image.width && top < image.height).then(|| {
            (
                (image.width - left).min(TILE),
                (image.height - top).min(TILE),
            )
        })
    }

    pub fn tile_count(self) -> usize {
        (0..=self.last_level())
            .map(|z| {
                let image = self.level(z);
                (image.width.div_ceil(TILE) * image.height.div_ceil(TILE)) as usize
            })
            .sum()
    }

    pub fn contains(self, [x, y]: Point) -> bool {
        (0.0..=f64::from(self.width)).contains(&x) && (0.0..=f64::from(self.height)).contains(&y)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Era {
    pub id: String,
    pub name: String,
    pub layers: Vec<Layer>,
    #[serde(deserialize_with = "unique_table")]
    pub vertices: BTreeMap<String, Point>,
    #[serde(deserialize_with = "unique_table")]
    pub features: BTreeMap<String, Feature>,
    pub next_id: u32,
}

// BTreeMap's default decoder silently replaces earlier entries with the same ID.
fn unique_table<'de, D, V>(decoder: D) -> Result<BTreeMap<String, V>, D::Error>
where
    D: serde::Deserializer<'de>,
    V: Deserialize<'de>,
{
    struct Table<T>(std::marker::PhantomData<T>);
    impl<'de, T: Deserialize<'de>> serde::de::Visitor<'de> for Table<T> {
        type Value = BTreeMap<String, T>;
        fn expecting(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str("an atlas table with unique keys")
        }
        fn visit_map<A: serde::de::MapAccess<'de>>(
            self,
            mut entries: A,
        ) -> Result<Self::Value, A::Error> {
            let mut result = BTreeMap::new();
            while let Some((id, value)) = entries.next_entry()? {
                if result.insert(id, value).is_some() {
                    return Err(serde::de::Error::custom("Duplicate atlas table ID"));
                }
            }
            Ok(result)
        }
    }
    decoder.deserialize_map(Table(std::marker::PhantomData))
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Layer {
    pub id: String,
    pub name: String,
    pub visible: bool,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(
    rename_all = "snake_case",
    tag = "kind",
    content = "coordinates",
    deny_unknown_fields
)]
pub enum Shape<V> {
    Marker(V),
    Line(Vec<V>),
    Territory(Vec<Part<V>>),
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Part<V> {
    pub outer: Vec<V>,
    pub holes: Vec<Vec<V>>,
}

impl<V> Shape<V> {
    pub fn vertices(&self) -> Box<dyn Iterator<Item = &V> + '_> {
        match self {
            Self::Marker(v) => Box::new(std::iter::once(v)),
            Self::Line(v) => Box::new(v.iter()),
            Self::Territory(parts) => Box::new(
                parts
                    .iter()
                    .flat_map(|p| p.outer.iter().chain(p.holes.iter().flatten())),
            ),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Feature<V = String> {
    pub name: String,
    pub layer: String,
    pub article: Option<String>,
    pub style: Style,
    pub shape: Shape<V>,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Style {
    pub fill: String,
    pub stroke: String,
    pub opacity: f64,
    #[serde(default = "opaque")]
    pub stroke_opacity: f64,
    pub width: f64,
    pub label: bool,
    pub icon: Icon,
}

fn opaque() -> f64 {
    1.0
}

impl Default for Style {
    fn default() -> Self {
        Self {
            fill: "#397d9b".into(),
            stroke: "#e2f2f8".into(),
            opacity: 0.55,
            stroke_opacity: 1.0,
            width: 2.0,
            label: true,
            icon: Icon::Circle,
        }
    }
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Icon {
    #[default]
    Circle,
    Diamond,
    Square,
    Star,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "kind", content = "value")]
pub enum VertexInput {
    New(Point),
    Existing(String),
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case", tag = "op", deny_unknown_fields)]
pub enum Edit {
    Settings {
        title: String,
        unit: String,
        units_per_pixel: f64,
    },
    ForkEra {
        from: String,
        name: String,
    },
    RenameEra {
        era: String,
        name: String,
    },
    DeleteEra {
        era: String,
    },
    AddLayer {
        era: String,
        name: String,
    },
    SetLayer {
        era: String,
        layer: Layer,
    },
    ShiftLayer {
        era: String,
        id: String,
        up: bool,
    },
    DeleteLayer {
        era: String,
        id: String,
    },
    PutFeature {
        era: String,
        id: Option<String>,
        feature: Feature<VertexInput>,
    },
    DeleteFeature {
        era: String,
        id: String,
    },
    MoveVertex {
        era: String,
        id: String,
        point: Point,
    },
    SplitEdge {
        era: String,
        from: String,
        to: String,
        point: Point,
    },
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct MapSummary {
    #[serde(default)]
    pub vector: bool,
    pub id: String,
    pub title: String,
    pub recovery: bool,
    pub saved: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OpenMap {
    pub map: MapDoc,
    pub token: String,
    pub dirty: bool,
    pub conflict: bool,
    pub can_undo: bool,
    pub can_redo: bool,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct FeatureLink {
    pub map: String,
    pub map_title: String,
    pub era: String,
    pub era_name: String,
    pub feature: String,
    pub name: String,
}

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DraftAction {
    Undo,
    Redo,
    Save,
    Discard,
    SaveCopy,
}

pub fn stable_id(id: &str) -> bool {
    id.len() == 32
        && id
            .bytes()
            .all(|b| b.is_ascii_digit() || matches!(b, b'a'..=b'f'))
}

const ARTICLE_PREFIX: &str = "<!-- loreforge-id: ";

pub fn article_id(body: &str) -> Option<&str> {
    article_ids(body).next_back()
}

pub(crate) fn article_ids(body: &str) -> impl DoubleEndedIterator<Item = &str> {
    crate::links::markers(body, ARTICLE_PREFIX).filter_map(marker_id)
}

pub(crate) fn marker_id(line: &str) -> Option<&str> {
    let id = line.strip_prefix(ARTICLE_PREFIX)?.strip_suffix(" -->")?;
    stable_id(id).then_some(id)
}

pub fn without_article_id(body: &str) -> String {
    crate::links::strip_markers(body, ARTICLE_PREFIX, marker_id)
}

pub fn attach_article_id(body: &str, id: &str) -> String {
    format!("{body}\n\n{ARTICLE_PREFIX}{id} -->\n")
}

pub(crate) fn label(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 200 && !value.chars().any(char::is_control)
}

fn local_id(id: &str) -> bool {
    crate::valid_id(id) && id.len() <= 32
}

fn unique<'a>(ids: impl Iterator<Item = &'a str>) -> bool {
    let mut seen = BTreeSet::new();
    ids.into_iter().all(|id| local_id(id) && seen.insert(id))
}

impl MapDoc {
    pub fn new(id: String, title: String, raster: Raster) -> Self {
        Self {
            version: 1,
            asset: id.clone(),
            id,
            title,
            raster,
            unit: "px".into(),
            units_per_pixel: 1.0,
            next_era: 1,
            eras: vec![Era {
                id: "present".into(),
                name: "Present".into(),
                layers: vec![Layer {
                    id: "places".into(),
                    name: "Places".into(),
                    visible: true,
                }],
                vertices: BTreeMap::new(),
                features: BTreeMap::new(),
                next_id: 1,
            }],
        }
    }

    pub fn validate(&self) -> Result<(), String> {
        if self.version != 1
            || !stable_id(&self.id)
            || !stable_id(&self.asset)
            || !self.raster.valid()
        {
            return Err("Unsupported atlas version, map ID or raster dimensions.".into());
        }
        if !label(&self.title)
            || !label(&self.unit)
            || self.unit.len() > 32
            || !(1e-12..=1e12).contains(&self.units_per_pixel)
        {
            return Err("Enter a map name, a unit of up to 32 bytes and a positive scale.".into());
        }
        if !(1..=64).contains(&self.eras.len()) || !unique(self.eras.iter().map(|e| e.id.as_str()))
        {
            return Err("A map requires 1 to 64 distinct eras.".into());
        }
        for era in &self.eras {
            era.validate(self.raster)?;
        }
        Ok(())
    }

    fn era(&mut self, id: &str) -> Result<&mut Era, String> {
        self.eras
            .iter_mut()
            .find(|era| era.id == id)
            .ok_or_else(|| "Era no longer exists.".into())
    }

    pub fn apply(&self, edit: Edit) -> Result<Self, String> {
        let mut next = self.clone();
        match edit {
            Edit::Settings {
                title,
                unit,
                units_per_pixel,
            } => {
                next.title = title;
                next.unit = unit;
                next.units_per_pixel = units_per_pixel;
            }
            Edit::ForkEra { from, name } => {
                let mut copy = next.era(&from)?.clone();
                loop {
                    copy.id = format!("era-{}", next.next_era);
                    next.next_era = next
                        .next_era
                        .checked_add(1)
                        .ok_or("Era identifier limit reached.")?;
                    if next.eras.iter().all(|e| e.id != copy.id) {
                        break;
                    }
                }
                copy.name = name;
                next.eras.push(copy);
            }
            Edit::RenameEra { era, name } => next.era(&era)?.name = name,
            Edit::DeleteEra { era } => {
                next.era(&era)?;
                next.eras.retain(|e| e.id != era);
            }
            Edit::AddLayer { era, name } => {
                let era = next.era(&era)?;
                let id = era.allocate()?;
                era.layers.push(Layer {
                    id,
                    name,
                    visible: true,
                });
            }
            Edit::SetLayer { era, layer } => {
                let target = next
                    .era(&era)?
                    .layers
                    .iter_mut()
                    .find(|l| l.id == layer.id)
                    .ok_or("Layer no longer exists.")?;
                *target = layer;
            }
            Edit::ShiftLayer { era, id, up } => {
                let layers = &mut next.era(&era)?.layers;
                let index = layers
                    .iter()
                    .position(|l| l.id == id)
                    .ok_or("Layer no longer exists.")?;
                let target = if up {
                    (index + 1).min(layers.len() - 1)
                } else {
                    index.saturating_sub(1)
                };
                layers.swap(index, target);
            }
            Edit::DeleteLayer { era, id } => {
                let era = next.era(&era)?;
                if era.features.values().any(|f| f.layer == id) {
                    return Err("Move or delete features on this layer before removing it.".into());
                }
                let position = era
                    .layers
                    .iter()
                    .position(|layer| layer.id == id)
                    .ok_or("Layer no longer exists.")?;
                era.layers.remove(position);
            }
            Edit::PutFeature { era, id, feature } => next.era(&era)?.put_feature(id, feature)?,
            Edit::DeleteFeature { era, id } => {
                let era = next.era(&era)?;
                era.features
                    .remove(&id)
                    .ok_or("Feature no longer exists.")?;
                era.prune();
            }
            Edit::MoveVertex { era, id, point } => {
                *next
                    .era(&era)?
                    .vertices
                    .get_mut(&id)
                    .ok_or("Vertex no longer exists.")? = point;
            }
            Edit::SplitEdge {
                era,
                from,
                to,
                point,
            } => {
                next.era(&era)?.split_edge(&from, &to, point)?;
            }
        }
        next.validate()?;
        Ok(next)
    }
}

impl Era {
    fn validate(&self, image: Raster) -> Result<(), String> {
        if !label(&self.name)
            || !(1..=128).contains(&self.layers.len())
            || !unique(self.layers.iter().map(|l| l.id.as_str()))
            || self.layers.iter().any(|l| !label(&l.name))
            || self.features.len() > MAX_FEATURES
            || self.vertices.len() > MAX_VERTICES
        {
            return Err("Invalid era name, layers or feature count.".into());
        }
        if self
            .vertices
            .iter()
            .any(|(id, point)| !local_id(id) || !image.contains(*point))
        {
            return Err("Vertices must have valid IDs and fall within the raster.".into());
        }
        let layers: BTreeSet<_> = self.layers.iter().map(|l| l.id.as_str()).collect();
        let mut used = BTreeSet::new();
        for (id, feature) in &self.features {
            if !local_id(id)
                || !label(&feature.name)
                || !layers.contains(feature.layer.as_str())
                || feature.article.as_ref().is_some_and(|id| !stable_id(id))
                || !feature.style.valid()
                || feature.shape.vertices().count() > MAX_SHAPE_POINTS
            {
                return Err(format!("Invalid feature {id}, styling or references."));
            }
            for vertex in feature.shape.vertices() {
                if !self.vertices.contains_key(vertex) {
                    return Err(format!("Missing vertex {vertex} in feature {id}."));
                }
                used.insert(vertex);
            }
            geometry::validate(&feature.shape, &self.vertices)
                .map_err(|e| format!("{}: {e}", feature.name))?;
        }
        if used.len() != self.vertices.len() {
            return Err("The era contains unreferenced vertices.".into());
        }
        Ok(())
    }

    fn allocate(&mut self) -> Result<String, String> {
        loop {
            let id = format!("id-{}", self.next_id);
            self.next_id = self
                .next_id
                .checked_add(1)
                .ok_or("Identifier limit reached.")?;
            if !self.vertices.contains_key(&id)
                && !self.features.contains_key(&id)
                && !self.layers.iter().any(|l| l.id == id)
            {
                return Ok(id);
            }
        }
    }

    fn prune(&mut self) {
        let used: BTreeSet<_> = self
            .features
            .values()
            .flat_map(|f| f.shape.vertices())
            .collect();
        self.vertices.retain(|id, _| used.contains(id));
    }

    fn put_feature(
        &mut self,
        id: Option<String>,
        feature: Feature<VertexInput>,
    ) -> Result<(), String> {
        if feature.shape.vertices().count() > MAX_SHAPE_POINTS {
            return Err("A feature can contain up to 1,024 vertices.".into());
        }
        let id = match id {
            Some(id) if self.features.contains_key(&id) => id,
            Some(_) => return Err("Feature no longer exists.".into()),
            None => self.allocate()?,
        };
        let mut vertex = |v| match v {
            VertexInput::Existing(id) if self.vertices.contains_key(&id) => Ok(id),
            VertexInput::Existing(_) => Err("Vertex no longer exists.".into()),
            VertexInput::New(point) => {
                let id = self.allocate()?;
                self.vertices.insert(id.clone(), point);
                Ok(id)
            }
        };
        let shape = match feature.shape {
            Shape::Marker(point) => Shape::Marker(vertex(point)?),
            Shape::Line(points) => Shape::Line(
                points
                    .into_iter()
                    .map(vertex)
                    .collect::<Result<_, String>>()?,
            ),
            Shape::Territory(parts) => Shape::Territory(
                parts
                    .into_iter()
                    .map(|part| {
                        Ok(Part {
                            outer: part
                                .outer
                                .into_iter()
                                .map(&mut vertex)
                                .collect::<Result<_, String>>()?,
                            holes: part
                                .holes
                                .into_iter()
                                .map(|ring| ring.into_iter().map(&mut vertex).collect())
                                .collect::<Result<_, String>>()?,
                        })
                    })
                    .collect::<Result<_, String>>()?,
            ),
        };
        self.features.insert(
            id,
            Feature {
                name: feature.name,
                layer: feature.layer,
                article: feature.article,
                style: feature.style,
                shape,
            },
        );
        self.prune();
        Ok(())
    }

    fn split_edge(&mut self, from: &str, to: &str, point: Point) -> Result<(), String> {
        let a = self.vertices.get(from).ok_or("Missing start vertex.")?;
        let b = self.vertices.get(to).ok_or("Missing end vertex.")?;
        let point = geometry::project(*a, *b, point)
            .ok_or("Choose two distinct vertices and a point between them.")?;
        let id = self.allocate()?;
        let mut used = false;
        let mut insert = |path: &mut Vec<String>, closed: bool| {
            let count = path.len().saturating_sub(usize::from(!closed));
            for i in (0..count).rev() {
                let a = &path[i];
                // The closing edge still points to the original first vertex.
                let b = &path[(i + 1) % path.len()];
                if (a == from && b == to) || (a == to && b == from) {
                    path.insert(i + 1, id.clone());
                    used = true;
                }
            }
        };
        for feature in self.features.values_mut() {
            match &mut feature.shape {
                Shape::Marker(_) => {}
                Shape::Line(line) => insert(line, false),
                Shape::Territory(parts) => {
                    for part in parts {
                        insert(&mut part.outer, true);
                        for hole in &mut part.holes {
                            insert(hole, true);
                        }
                    }
                }
            }
        }
        if !used {
            return Err("The chosen vertices do not form an edge.".into());
        }
        self.vertices.insert(id, point);
        Ok(())
    }
}

impl Style {
    fn valid(&self) -> bool {
        let color = |s: &str| {
            s.len() == 7
                && s.starts_with('#')
                && s.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
        };
        color(&self.fill)
            && color(&self.stroke)
            && (0.0..=1.0).contains(&self.opacity)
            && (0.0..=1.0).contains(&self.stroke_opacity)
            && (0.0..=24.0).contains(&self.width)
    }
}
