//! Version-neutral address lookup. Never publish a catalog as a map.
use super::{
    vector::{Art, Child, Container, Geometry, Ink, Item, MapV2, Paint, Semantic},
    *,
};
use crate::chronology::AtlasTarget;
#[derive(Deserialize)]
struct Version {
    version: u32,
}
pub(crate) fn version(bytes: &[u8]) -> Result<u32, String> {
    serde_json::from_slice::<Version>(bytes)
        .map(|v| v.version)
        .map_err(|e| e.to_string())
}
pub enum Document {
    V1(MapDoc),
    V2(MapV2),
}
impl Document {
    pub fn parse(bytes: &[u8], id: &str) -> Result<Self, String> {
        match version(bytes)? {
            1 => storage::parse_map(bytes, id).map(Self::V1),
            2 => {
                let m = MapV2::parse(bytes)?;
                if m.id != id {
                    return Err("Wrong map filename".into());
                }
                Ok(Self::V2(m))
            }
            _ => Err("Unsupported Atlas version".into()),
        }
    }
    pub fn assets(&self) -> Vec<(String, Raster)> {
        match self {
            Self::V1(m) => vec![(m.asset.clone(), m.raster)],
            Self::V2(m) => m.assets(),
        }
    }
    pub fn catalog(&self) -> Catalog {
        match self {
            Self::V1(m) => m.into(),
            Self::V2(m) => m.into(),
        }
    }
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Catalog {
    pub id: String,
    pub title: String,
    pub eras: Vec<CatalogEra>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct CatalogEra {
    pub id: String,
    pub name: String,
    pub layers: BTreeSet<String>,
    pub features: BTreeMap<String, Target>,
}
#[derive(Debug, Serialize, Deserialize)]
pub struct Target {
    pub name: String,
    pub article: Option<String>,
}
impl From<&MapDoc> for Catalog {
    fn from(m: &MapDoc) -> Self {
        Self {
            id: m.id.clone(),
            title: m.title.clone(),
            eras: m
                .eras
                .iter()
                .map(|e| CatalogEra {
                    id: e.id.clone(),
                    name: e.name.clone(),
                    layers: e.layers.iter().map(|l| l.id.clone()).collect(),
                    features: e
                        .features
                        .iter()
                        .map(|(id, i)| {
                            (
                                id.clone(),
                                Target {
                                    name: i.name.clone(),
                                    article: i.article.clone(),
                                },
                            )
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}
impl From<&MapV2> for Catalog {
    fn from(m: &MapV2) -> Self {
        Self {
            id: m.id.clone(),
            title: m.title.clone(),
            eras: m
                .eras
                .iter()
                .map(|e| CatalogEra {
                    id: e.id.clone(),
                    name: e.name.clone(),
                    layers: e.layers.keys().cloned().collect(),
                    features: e
                        .items
                        .iter()
                        .filter_map(|(id, i)| {
                            Some((
                                id.clone(),
                                Target {
                                    name: i.name.clone(),
                                    article: i.semantic.as_ref()?.article.clone(),
                                },
                            ))
                        })
                        .collect(),
                })
                .collect(),
        }
    }
}
impl Catalog {
    pub fn has(&self, t: &AtlasTarget) -> bool {
        t.map_id() == self.id
            && self.eras.iter().any(|e| {
                e.id == t.era_id()
                    && match t {
                        AtlasTarget::Era { .. } => true,
                        AtlasTarget::Layer { layer, .. } => e.layers.contains(layer),
                        AtlasTarget::Feature { feature, .. } => e.features.contains_key(feature),
                    }
            })
    }
    pub fn article_links<'a>(&'a self, old: Option<&Self>) -> BTreeSet<&'a str> {
        let mut add = BTreeSet::new();
        for era in &self.eras {
            let before = old.and_then(|c| c.eras.iter().find(|e| e.id == era.id));
            for (k, f) in &era.features {
                if let Some(a) = f.article.as_deref() {
                    if before
                        .and_then(|e| e.features.get(k))
                        .and_then(|v| v.article.as_deref())
                        != Some(a)
                    {
                        add.insert(a);
                    }
                }
            }
        }
        add
    }
}
impl MapV2 {
    pub fn migrate(m: &MapDoc) -> Result<Self, String> {
        m.validate()?;
        let mut out = Self::blank(m.id.clone(), m.title.clone(), m.raster);
        out.eras.clear();
        out.unit = m.unit.clone();
        out.units_per_pixel = m.units_per_pixel;
        for old in &m.eras {
            let mut sheet = Self::blank(m.id.clone(), m.title.clone(), m.raster)
                .eras
                .remove(0);
            sheet.id = old.id.clone();
            sheet.name = old.name.clone();
            sheet.vertices = old.vertices.clone();
            let root = storage::new_id();
            let raster = storage::new_id();
            let mut base = Container::new("Reference".into());
            base.children.push(Child::new("item", &raster));
            sheet.roots = vec![root.clone()];
            sheet.layers = BTreeMap::from([(root, base)]);
            sheet.items.insert(
                raster,
                Item::art(
                    "Original PNG".into(),
                    Art::Raster {
                        asset: m.asset.clone(),
                        size: m.raster,
                        matrix: vector::path::IDENTITY,
                    },
                    None,
                ),
            );
            for l in &old.layers {
                sheet.roots.push(l.id.clone());
                let mut c = Container::new(l.name.clone());
                c.visible = l.visible;
                sheet.layers.insert(l.id.clone(), c);
            }
            for (k, f) in &old.features {
                let s = &f.style;
                let ink = Ink {
                    fill: Paint::solid(&s.fill),
                    stroke: Paint::solid(&s.stroke),
                    fill_alpha: s.opacity,
                    stroke_alpha: s.stroke_opacity,
                    width: s.width,
                    label: s.label,
                    icon: format!("{:?}", s.icon).to_lowercase(),
                    cap: "butt".into(),
                    join: "miter".into(),
                    ..Ink::default()
                };
                let key = sheet.style_key(ink);
                let category = match f.shape {
                    Shape::Marker(_) => "place",
                    Shape::Line(_) => "route",
                    Shape::Territory(_) => "territory",
                };
                sheet.items.insert(
                    k.clone(),
                    Item {
                        name: f.name.clone(),
                        locked: false,
                        visible: true,
                        opacity: 1.,
                        style: Some(key),
                        semantic: Some(Semantic {
                            category: category.into(),
                            article: f.article.clone(),
                            properties: BTreeMap::new(),
                        }),
                        geometry: Geometry::Geo(f.shape.clone()),
                    },
                );
                sheet
                    .layers
                    .get_mut(&f.layer)
                    .unwrap()
                    .children
                    .push(Child::new("item", k));
            }
            out.eras.push(sheet)
        }
        out.validate()?;
        Ok(out)
    }
}
