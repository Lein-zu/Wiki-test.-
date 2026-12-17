use leptos::prelude::*;
use loreforge_core::atlas::{Edit, Era, Feature, OpenMap, Part, Point, Shape, Style, VertexInput};
use serde::{Deserialize, Serialize};

use super::{AtlasState, Id, Measurement, Topology};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub(super) enum Kind {
    Marker,
    Line,
    Territory,
}

impl Kind {
    pub fn name(self) -> &'static str {
        match self {
            Self::Marker => "Marker",
            Self::Line => "Polyline",
            Self::Territory => "Territory",
        }
    }

    pub fn of<V>(shape: &Shape<V>) -> Self {
        match shape {
            Shape::Marker(_) => Self::Marker,
            Shape::Line(_) => Self::Line,
            Shape::Territory(_) => Self::Territory,
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub(super) struct Sketch {
    pub token: String,
    pub id: Option<String>,
    pub name: String,
    pub layer: String,
    pub kind: Kind,
    pub style: Style,
    pub article: Option<String>,
    pub slug: String,
    pub parts: Vec<Part<VertexInput>>,
    pub active: (usize, Option<usize>),
    pub snap: bool,
}

impl Sketch {
    fn new(map: &OpenMap, era: &Era, kind: Kind, id: Option<String>) -> Self {
        let mut draft = Self {
            token: map.token.clone(),
            id,
            name: String::new(),
            layer: era
                .layers
                .iter()
                .rev()
                .find(|l| l.visible)
                .unwrap_or(&era.layers[0])
                .id
                .clone(),
            kind,
            style: Style::default(),
            article: None,
            slug: String::new(),
            parts: vec![Part {
                outer: Vec::new(),
                holes: Vec::new(),
            }],
            active: (0, None),
            snap: true,
        };
        if let Some(feature) = draft.id.as_ref().and_then(|id| era.features.get(id)) {
            draft.name.clone_from(&feature.name);
            draft.layer.clone_from(&feature.layer);
            draft.style.clone_from(&feature.style);
            draft.article.clone_from(&feature.article);
            draft.kind = Kind::of(&feature.shape);
            let copy =
                |points: &[String]| points.iter().cloned().map(VertexInput::Existing).collect();
            match &feature.shape {
                Shape::Marker(id) => draft.parts[0].outer.push(VertexInput::Existing(id.clone())),
                Shape::Line(points) => draft.parts[0].outer = copy(points),
                Shape::Territory(parts) => {
                    draft.parts = parts
                        .iter()
                        .map(|part| Part {
                            outer: copy(&part.outer),
                            holes: part.holes.iter().map(|h| copy(h)).collect(),
                        })
                        .collect();
                }
            }
        }
        draft
    }

    pub(super) fn ring(&mut self) -> Option<&mut Vec<VertexInput>> {
        let part = self.parts.get_mut(self.active.0)?;
        match self.active.1 {
            None => Some(&mut part.outer),
            Some(idx) => part.holes.get_mut(idx),
        }
    }

    pub(super) fn append_part(&mut self, hole: bool) {
        if hole {
            let Some(part) = self.parts.get_mut(self.active.0) else {
                return;
            };
            part.holes.push(Vec::new());
            self.active.1 = Some(part.holes.len() - 1);
        } else {
            self.parts.push(Part {
                outer: Vec::new(),
                holes: Vec::new(),
            });
            self.active = (self.parts.len() - 1, None);
        }
    }

    pub(super) fn remove_ring(&mut self) {
        if let Some(hole) = self.active.1 {
            if let Some(part) = self.parts.get_mut(self.active.0) {
                if hole < part.holes.len() {
                    part.holes.remove(hole);
                }
            }
        } else if self.parts.len() > 1 && self.active.0 < self.parts.len() {
            self.parts.remove(self.active.0);
        } else if let Some(part) = self.parts.first_mut() {
            part.outer.clear();
            part.holes.clear();
        }
        self.active = (0, None);
    }

    fn count(&self) -> usize {
        self.parts
            .iter()
            .map(|part| part.outer.len() + part.holes.iter().map(Vec::len).sum::<usize>())
            .sum()
    }

    fn as_edit(&self, era: String, article: Option<String>) -> Result<Edit, String> {
        let points = self.parts.first().ok_or("No geometry in this sketch.")?;
        let shape = match self.kind {
            Kind::Marker => Shape::Marker(
                points
                    .outer
                    .first()
                    .ok_or("Place the marker on the map first.")?
                    .clone(),
            ),
            Kind::Line => Shape::Line(points.outer.clone()),
            Kind::Territory => Shape::Territory(self.parts.clone()),
        };
        Ok(Edit::PutFeature {
            era,
            id: self.id.clone(),
            feature: Feature {
                name: self.name.clone(),
                layer: self.layer.clone(),
                style: self.style.clone(),
                article,
                shape,
            },
        })
    }
}

impl AtlasState {
    fn sketch_key(self) -> Option<String> {
        let id = self.map()?.map.id.clone();
        let era = self.era.get_untracked();
        let path = self
            .editor
            .workspace
            .with_untracked(|info| info.path.clone());
        Some(format!("loreforge-atlas-sketch/v1/{path}/{id}/{era}"))
    }

    fn sketch_storage() -> Result<web_sys::Storage, String> {
        window()
            .local_storage()
            .ok()
            .flatten()
            .ok_or_else(|| "Sketch recovery storage is unavailable.".into())
    }

    pub(super) fn load_sketch(self) {
        let Some(key) = self.sketch_key() else {
            self.sketch.set(None);
            return;
        };
        let result = Self::sketch_storage().and_then(|storage| {
            match storage
                .get_item(&key)
                .map_err(|_| "Could not read sketch recovery.")?
            {
                Some(json) => serde_json::from_str(&json)
                    .map(Some)
                    .map_err(|e| e.to_string()),
                None => Ok(None),
            }
        });
        match result {
            Ok(draft) => self.sketch.set(draft),
            Err(error) => {
                self.sketch.set(None);
                self.editor.message.set(error);
            }
        }
    }

    fn store_sketch(self, sketch: Option<&Sketch>) -> Result<(), String> {
        let Some(key) = self.sketch_key() else {
            return Ok(());
        };
        let store = Self::sketch_storage()?;
        match sketch {
            Some(sketch) => store.set_item(
                &key,
                &serde_json::to_string(sketch).map_err(|e| e.to_string())?,
            ),
            None => store.remove_item(&key),
        }
        .map_err(|_| {
            "Could not write sketch recovery. Apply the sketch to preserve your work.".into()
        })
    }

    fn set_sketch(self, sketch: Option<Sketch>) {
        let stored = self.store_sketch(sketch.as_ref());
        self.editor
            .sketch_at_risk
            .set(stored.is_err() && sketch.is_some());
        if let Err(error) = stored {
            self.editor.message.set(error);
        }
        self.sketch.set(sketch);
    }

    pub(super) fn sketch_update(self, update: impl FnOnce(&mut Sketch)) {
        if let Some(mut sketch) = self.sketch.get_untracked() {
            update(&mut sketch);
            self.set_sketch(Some(sketch));
        }
    }

    pub(super) fn sketch_begin(self, kind: Kind, id: Option<String>) {
        let Some(map) = self.map() else {
            return;
        };
        let era = self.epoch_era(&map, &self.era.get_untracked());
        self.topology.set(Topology::Select);
        self.measurement.set(Measurement::Off);
        self.set_sketch(Some(Sketch::new(&map, era, kind, id)));
    }

    pub(super) fn sketch_cancel(self) {
        self.set_sketch(None);
    }

    pub(super) fn sketch_apply(self) {
        let (Some(map), Some(sketch)) = (self.map(), self.sketch.get_untracked()) else {
            return;
        };
        let era = self.era.get_untracked();
        self.editor.run(async move {
            if sketch.token != map.token {
                return Err("This sketch starts from an older map revision. Review the current map before replacing the sketch.".into());
            }
            let edit = sketch.as_edit(era.clone(), sketch.article.clone())?;
            map.map.apply(edit.clone())?;
            let edit = if sketch.slug.trim().is_empty() { edit } else {
                let slug = sketch.slug.trim();
                let stable: String = self.editor.call("atlas_bind_article", Id { id: slug }).await?;
                self.editor.article_bound(slug);
                sketch.as_edit(era, Some(stable))?
            };
            self.edit_now(&map, edit).await?;
            if let Some(id) = &sketch.id {
                self.selected.set(id.clone());
            } else if let Some(updated) = self.map() {
                let era_id = self.era.get_untracked();
                let previous = self.epoch_era(&map, &era_id);
                let current = self.epoch_era(&updated, &era_id);
                if let Some(id) = current.features.keys().find(|id| !previous.features.contains_key(*id)) {
                    self.selected.set(id.clone());
                }
            }
            self.editor.sketch_at_risk.set(false);
            self.sketch.set(None);
            self.store_sketch(None).map_err(|_|"Feature applied. An old sketch could not be cleared from local recovery.")?;
            Ok("Feature edit stored in recovery.".into())
        });
    }

    pub(super) fn add_sketch_point(self, point: Point, nearest: Option<String>) {
        self.sketch_update(|draft| {
            if draft.count() >= 1024 {
                self.editor
                    .message
                    .set("Feature limit reached (1,024 vertices).".into());
                return;
            }
            let vertex = if draft.snap {
                nearest
                    .map(VertexInput::Existing)
                    .unwrap_or(VertexInput::New(point))
            } else {
                VertexInput::New(point)
            };
            let marker = draft.kind == Kind::Marker;
            let closed = draft.kind == Kind::Territory;
            if let Some(ring) = draft.ring() {
                if marker {
                    ring.clear();
                }
                if closed && ring.len() >= 3 && ring.first() == Some(&vertex) {
                    self.editor
                        .message
                        .set("Rings close automatically. Apply the feature when ready.".into());
                    return;
                }
                if ring.last().is_none_or(|last| last != &vertex) {
                    ring.push(vertex);
                }
            }
        });
    }
}
