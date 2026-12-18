//! Versioned portable metadata, shared by the desktop index and the UI.
use std::{
    cmp::Ordering,
    collections::{BTreeMap, BTreeSet},
};

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};

use crate::{
    atlas::stable_id,
    chronology::{AtlasTarget, DateRef, Moment},
    links, valid_id,
};

pub const FILE: &str = "metadata.loreforge.json";
pub const MAX_BYTES: usize = 4 * 1024 * 1024;
const START: &str = "<!-- loreforge-metadata\n";
const END: &str = "\n-->";
const VERSION: u32 = 1;

fn version() -> u32 {
    VERSION
}
fn check_version(v: u32) -> Result<(), String> {
    if v == VERSION {
        Ok(())
    } else {
        Err(format!(
            "Unsupported metadata schema {v}; preserve the original file and upgrade Loreforge."
        ))
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ArticleMetadata {
    #[serde(default = "version")]
    pub version: u32,
    #[serde(default)]
    pub tags: BTreeSet<String>,
    #[serde(default)]
    pub properties: BTreeMap<String, Value>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub canon: Option<String>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
impl Default for ArticleMetadata {
    fn default() -> Self {
        Self {
            version: VERSION,
            tags: BTreeSet::new(),
            properties: BTreeMap::new(),
            canon: None,
            extra: BTreeMap::new(),
        }
    }
}

/// Traverse only known typed lists. Opaque future payloads are not references.
pub(crate) fn properties(fields: &BTreeMap<String, Value>) -> impl Iterator<Item = &Value> {
    let mut pending: Vec<_> = fields.values().collect();
    std::iter::from_fn(move || {
        let item = pending.pop()?;
        if item["type"] == "list" {
            if let Some(items) = item["value"].as_array() {
                pending.extend(items);
            }
        }
        Some(item)
    })
}

impl ArticleMetadata {
    pub fn validate(&self) -> Result<(), String> {
        check_version(self.version)?;
        for tag in &self.tags {
            validate_path(tag)?;
        }
        if self.canon.as_ref().is_some_and(|s| !valid_label(s)) {
            return Err("Invalid canon status.".into());
        }
        for (key, value) in &self.properties {
            if !valid_label(key) {
                return Err(format!("Invalid property name: {key}"));
            }
            validate_property(value, 0).map_err(|e| format!("{key}: {e}"))?;
        }
        Ok(())
    }
    pub fn article_targets(&self) -> BTreeSet<String> {
        properties(&self.properties)
            .filter(|p| p["type"] == "article")
            .filter_map(|p| p["value"].as_str().map(str::to_owned))
            .collect()
    }

    pub fn apply_template(&mut self, template: &Template) {
        for (name, value) in &template.properties {
            self.properties
                .entry(name.clone())
                .or_insert_with(|| value.clone());
        }
    }
    pub fn add_tag(&mut self, registry: &Registry, tag: &str) -> Result<(), String> {
        let id = registry.active_id(tag).ok_or("Choose an active tag.")?;
        self.tags.retain(|old| registry.active_id(old) != Some(id));
        self.tags.insert(id.to_owned());
        Ok(())
    }
    pub fn remove_tag(&mut self, registry: &Registry, tag: &str) {
        let canonical = registry.active_id(tag);
        self.tags.retain(|old| {
            old != tag && (canonical.is_none() || registry.active_id(old) != canonical)
        });
    }
}

/// A single leading, namespaced comment. Never interpret examples later in the document.
pub fn split(body: &str) -> Result<(Option<&str>, &str), String> {
    let body = body.strip_prefix('\u{feff}').unwrap_or(body);
    // Accommodate CRLF from external Markdown editors without touching prose line endings.
    let (header, inner) = if let Some(inner) = body.strip_prefix(START) {
        (START, inner)
    } else if let Some(inner) = body.strip_prefix("<!-- loreforge-metadata\r\n") {
        ("<!-- loreforge-metadata\r\n", inner)
    } else if body.starts_with("<!-- loreforge-metadata") {
        return Err("Malformed Loreforge metadata header.".into());
    } else {
        return Ok((None, body));
    };
    let end = inner.find(END).ok_or("Metadata comment is not closed.")?;
    if end > MAX_BYTES {
        return Err("Article metadata exceeds 4 MiB.".into());
    }
    let rest = &body[header.len() + end + END.len()..];
    let rest = rest
        .strip_prefix("\r\n")
        .or_else(|| rest.strip_prefix('\n'))
        .unwrap_or(rest);
    Ok((Some(&inner[..end]), rest))
}

pub fn read(body: &str) -> Result<ArticleMetadata, String> {
    let (raw, _) = split(body)?;
    let data = match raw {
        Some(raw) => crate::metadata_json::parse(raw)
            .map_err(|e| format!("Invalid article metadata: {e}"))?,
        None => ArticleMetadata::default(),
    };
    data.validate()?;
    Ok(data)
}

pub fn write(body: &str, data: &ArticleMetadata) -> Result<String, String> {
    // Refuse to overwrite a malformed or newer block through structured editing.
    read(body)?;
    data.validate()?;
    let (_, prose) = split(body)?;
    // Never emit an HTML-comment terminator or nested comment inside JSON strings.
    let value = serde_json::to_string_pretty(data)
        .map_err(|e| e.to_string())?
        .replace('<', "\\u003c")
        .replace('>', "\\u003e");
    if value.len() > MAX_BYTES {
        return Err("Article metadata exceeds 4 MiB.".into());
    }
    let bom = if body.starts_with('\u{feff}') {
        "\u{feff}"
    } else {
        ""
    };
    Ok(format!("{bom}{START}{value}{END}\n{prose}"))
}

fn valid_label(s: &str) -> bool {
    !s.is_empty() && s.trim() == s && s.len() <= 240 && !s.chars().any(char::is_control)
}
fn validate_path(path: &str) -> Result<(), String> {
    if path.len() > 512 || !path.split('/').all(valid_label) || path.contains('\\') {
        return Err("Tags use nonempty slash-separated names without control characters.".into());
    }
    Ok(())
}
pub fn valid_color(color: &str) -> bool {
    color.len() == 7 && color.starts_with('#') && color[1..].bytes().all(|b| b.is_ascii_hexdigit())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Tag {
    pub path: String,
    #[serde(default = "default_color")]
    pub color: String,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub redirect: Option<String>,
    #[serde(default, skip_serializing_if = "is_false")]
    pub removed: bool,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
fn is_false(value: &bool) -> bool {
    !*value
}
fn default_color() -> String {
    "#7c92ad".into()
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Template {
    #[serde(default)]
    pub properties: BTreeMap<String, Value>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registry {
    #[serde(default = "version")]
    pub version: u32,
    #[serde(default)]
    pub tags: BTreeMap<String, Tag>,
    #[serde(default = "builtins")]
    pub templates: BTreeMap<String, Template>,
    #[serde(flatten)]
    pub extra: BTreeMap<String, Value>,
}
fn builtins() -> BTreeMap<String, Template> {
    [
        (
            "Character",
            vec![
                ("Name", "text"),
                ("Species", "text"),
                ("Affiliations", "list"),
            ],
        ),
        (
            "Country",
            vec![
                ("Name", "text"),
                ("Population", "number"),
                ("Government", "text"),
            ],
        ),
        (
            "Settlement",
            vec![
                ("Name", "text"),
                ("Population", "number"),
                ("Description", "text"),
            ],
        ),
        (
            "Organization",
            vec![("Name", "text"), ("Purpose", "text"), ("Members", "list")],
        ),
        (
            "Religion",
            vec![("Name", "text"), ("Beliefs", "text"), ("Practices", "list")],
        ),
    ]
    .into_iter()
    .map(|(name, fields)| {
        let properties = fields
            .into_iter()
            .map(|(key, kind)| {
                let value = match kind {
                    "number" => json!(0),
                    "list" => json!([]),
                    _ => json!(""),
                };
                (key.to_owned(), json!({"type":kind,"value":value}))
            })
            .collect();
        (
            name.to_owned(),
            Template {
                properties,
                extra: BTreeMap::new(),
            },
        )
    })
    .collect()
}
impl Default for Registry {
    fn default() -> Self {
        Self {
            version: VERSION,
            tags: BTreeMap::new(),
            templates: builtins(),
            extra: BTreeMap::new(),
        }
    }
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "op", rename_all = "snake_case")]
pub enum RegistryEdit {
    Create {
        path: String,
        color: String,
    },
    Rename {
        id: String,
        path: String,
    },
    Color {
        id: String,
        color: String,
    },
    Merge {
        from: String,
        into: String,
    },
    Remove {
        id: String,
    },
    PutTemplate {
        name: String,
        properties: BTreeMap<String, Value>,
    },
    RemoveTemplate {
        name: String,
    },
}

impl Registry {
    pub fn parse(raw: &str) -> Result<Self, String> {
        if raw.len() > MAX_BYTES {
            return Err("Metadata registry exceeds 4 MiB.".into());
        }
        let registry: Self = crate::metadata_json::parse(raw)
            .map_err(|e| format!("Invalid metadata registry: {e}"))?;
        registry.validate()?;
        Ok(registry)
    }
    pub fn serialize(&self) -> Result<String, String> {
        self.validate()?;
        let raw = format!(
            "{}\n",
            serde_json::to_string_pretty(self).map_err(|e| e.to_string())?
        );
        if raw.len() > MAX_BYTES {
            return Err("Metadata registry exceeds 4 MiB.".into());
        }
        Ok(raw)
    }
    pub fn validate(&self) -> Result<(), String> {
        check_version(self.version)?;
        let mut paths = BTreeSet::new();
        let mut checked = BTreeSet::new();
        for (id, tag) in &self.tags {
            validate_path(id)?;
            validate_path(&tag.path)?;
            if !valid_color(&tag.color) {
                return Err("Tag colors must be #RRGGBB.".into());
            }
            if !tag.removed && tag.redirect.is_none() && !paths.insert(tag.path.to_lowercase()) {
                return Err("Multiple active tags have the same name.".into());
            }
            if tag.removed && tag.redirect.is_some() {
                return Err("Removed tags cannot redirect.".into());
            }
            let mut visited = BTreeSet::new();
            let mut current = id;
            while let Some(next) = self.tags.get(current).and_then(|t| t.redirect.as_ref()) {
                if checked.contains(current) {
                    break;
                }
                if !visited.insert(current) || !self.tags.contains_key(next) {
                    return Err("Cyclic or dangling tag redirect.".into());
                }
                current = next;
            }
            checked.extend(visited);
        }
        for (name, template) in &self.templates {
            if !valid_label(name) {
                return Err("Invalid template name.".into());
            }
            ArticleMetadata {
                properties: template.properties.clone(),
                ..Default::default()
            }
            .validate()?;
        }
        Ok(())
    }
    /// Unknown IDs from externally authored Markdown are retained and shown separately.
    pub fn active_id<'a>(&'a self, id: &'a str) -> Option<&'a str> {
        let mut current = id;
        for _ in 0..=self.tags.len() {
            match self.tags.get(current) {
                Some(t) if t.removed => return None,
                Some(t) => match &t.redirect {
                    Some(next) => current = next,
                    None => return Some(current),
                },
                None => return Some(current),
            }
        }
        None
    }
    pub fn path<'a>(&'a self, id: &'a str) -> Option<&'a str> {
        let id = self.active_id(id)?;
        Some(self.tags.get(id).map_or(id, |t| t.path.as_str()))
    }
    pub fn color<'a>(&'a self, id: &'a str) -> &'a str {
        self.active_id(id)
            .and_then(|id| self.tags.get(id))
            .map_or("#7c92ad", |t| t.color.as_str())
    }
    pub fn active_tags(&self) -> Vec<(String, String)> {
        let mut items: Vec<_> = self
            .tags
            .iter()
            .filter(|(_, t)| !t.removed && t.redirect.is_none())
            .map(|(id, t)| (id.clone(), t.path.clone()))
            .collect();
        items.sort_by(|a, b| a.1.cmp(&b.1).then(a.0.cmp(&b.0)));
        items
    }
    pub fn edit(&mut self, edit: RegistryEdit) -> Result<(), String> {
        let mut next = self.clone();
        match edit {
            RegistryEdit::Create { path, color } => {
                validate_path(&path)?;
                let mut id = path.clone();
                let mut suffix = 2;
                while next.tags.contains_key(&id) {
                    id = format!("{path}~{suffix}");
                    suffix += 1;
                }
                next.tags.insert(
                    id,
                    Tag {
                        path,
                        color,
                        redirect: None,
                        removed: false,
                        extra: BTreeMap::new(),
                    },
                );
            }
            RegistryEdit::Rename { id, path } => {
                validate_path(&path)?;
                let old = next
                    .tags
                    .get(&id)
                    .filter(|t| !t.removed && t.redirect.is_none())
                    .ok_or("Unknown active tag.")?
                    .path
                    .clone();
                let prefix = format!("{old}/");
                if path.starts_with(&prefix) {
                    return Err("Cannot move a tag beneath itself.".into());
                }
                for tag in next
                    .tags
                    .values_mut()
                    .filter(|t| !t.removed && t.redirect.is_none())
                {
                    if tag.path == old {
                        tag.path = path.clone();
                    } else if let Some(tail) = tag.path.strip_prefix(&prefix) {
                        tag.path = format!("{path}/{tail}");
                    }
                }
            }
            RegistryEdit::Color { id, color } => next.live_mut(&id)?.color = color,
            RegistryEdit::Merge { from, into } => {
                if from == into {
                    return Err("Cannot merge a tag into itself.".into());
                }
                next.live_mut(&into)?;
                next.live_mut(&from)?.redirect = Some(into);
            }
            RegistryEdit::Remove { id } => next.live_mut(&id)?.removed = true,
            RegistryEdit::PutTemplate { name, properties } => {
                next.templates.entry(name).or_default().properties = properties;
            }
            RegistryEdit::RemoveTemplate { name } => {
                next.templates.remove(&name).ok_or("Unknown template.")?;
            }
        }
        next.validate()?;
        *self = next;
        Ok(())
    }
    fn live_mut(&mut self, id: &str) -> Result<&mut Tag, String> {
        self.tags
            .get_mut(id)
            .filter(|t| !t.removed && t.redirect.is_none())
            .ok_or("Unknown active tag.".into())
    }
}

pub const PROPERTY_TYPES: &[&str] = &[
    "text", "number", "boolean", "date", "quantity", "article", "list", "atlas", "calendar",
];

/// Typed envelopes are kept as JSON values to retain future types and fields.
pub fn validate_property(property: &Value, depth: usize) -> Result<(), String> {
    if depth > 32 {
        return Err("Nested properties exceed 32 levels.".into());
    }
    let kind = property
        .get("type")
        .and_then(Value::as_str)
        .ok_or("Expected a typed property object.")?;
    if !PROPERTY_TYPES.contains(&kind) {
        return Ok(());
    } // forward-compatible opaque type
    let value = property.get("value").ok_or("Missing property value.")?;
    match kind {
        "text" if value.is_string() => Ok(()),
        "number" if value.is_number() => Ok(()),
        "boolean" if value.is_boolean() => Ok(()),
        "quantity"
            if value.get("amount").is_some_and(Value::is_number)
                && value
                    .get("unit")
                    .and_then(Value::as_str)
                    .is_some_and(valid_label) =>
        {
            Ok(())
        }
        "article" if value.as_str().is_some_and(links::valid_target) => Ok(()),
        "calendar" if value.as_str().is_some_and(valid_id) => Ok(()),
        "date" => {
            let date: DateRef =
                serde_json::from_value(value.clone()).map_err(|e| format!("Invalid date: {e}"))?;
            match date {
                DateRef::Civil { calendar, date }
                    if valid_id(&calendar)
                        && valid_id(&date.rule)
                        && date.era.as_deref().is_none_or(valid_id)
                        && date.day > 0 =>
                {
                    Ok(())
                }
                DateRef::Moment { moment } if valid_id(&moment.axis) => Ok(()),
                _ => Err("Invalid date identity or ordinal.".into()),
            }
        }
        "atlas" => {
            let target: AtlasTarget = serde_json::from_value(value.clone())
                .map_err(|e| format!("Invalid atlas target: {e}"))?;
            if matches!(&target, AtlasTarget::Feature {feature,..} if valid_id(feature))
                && stable_id(target.map_id())
                && valid_id(target.era_id())
            {
                Ok(())
            } else {
                Err("Expected a valid atlas feature reference.".into())
            }
        }
        "list" => {
            for item in value
                .as_array()
                .ok_or("Lists contain typed property objects.")?
            {
                validate_property(item, depth + 1)?;
            }
            Ok(())
        }
        _ => Err(format!("Value does not match the {kind} type.")),
    }
}

pub fn property_from_input(kind: &str, text: &str) -> Result<Value, String> {
    if !PROPERTY_TYPES.contains(&kind) {
        return Err("Unsupported property type.".into());
    }
    let value = match kind {
        "text" | "article" | "calendar" => json!(text),
        _ => crate::metadata_json::parse(text)
            .map_err(|e| format!("Expected JSON for {kind}: {e}"))?,
    };
    let property = json!({"type": kind, "value": value});
    validate_property(&property, 0)?;
    Ok(property)
}

/// Updating a known value retains unknown envelope and object members.
pub fn set_property(
    data: &mut ArticleMetadata,
    name: String,
    mut property: Value,
) -> Result<(), String> {
    if !valid_label(&name) {
        return Err("Invalid property name.".into());
    }
    validate_property(&property, 0)?;
    let merge_object = property.get("type").and_then(Value::as_str) == Some("quantity");
    if let Some(old) = data.properties.get(&name) {
        if old.get("type") != property.get("type") {
            return Err("Remove the existing property explicitly before changing its type.".into());
        }
        if let (Some(old), Some(new)) = (old.as_object(), property.as_object_mut()) {
            for (key, value) in old {
                if key == "value" {
                    if !merge_object {
                        continue;
                    }
                    if let (Some(old_value), Some(new_value)) = (
                        value.as_object(),
                        new.get_mut(key).and_then(Value::as_object_mut),
                    ) {
                        for (k, v) in old_value {
                            new_value.entry(k.clone()).or_insert_with(|| v.clone());
                        }
                    }
                } else {
                    new.entry(key.clone()).or_insert_with(|| value.clone());
                }
            }
        }
    }
    validate_property(&property, 0)?;
    data.properties.insert(name, property);
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub data: Option<ArticleMetadata>,
    pub issue: Option<String>,
}
impl Entry {
    pub fn from_body(id: &str, body: &str) -> Self {
        match read(body) {
            Ok(data) => Self {
                id: id.into(),
                data: Some(data),
                issue: None,
            },
            Err(issue) => Self {
                id: id.into(),
                data: None,
                issue: Some(issue),
            },
        }
    }
}
#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct Index {
    pub registry: Registry,
    pub expected: Option<String>,
    pub issue: Option<String>,
    pub articles: Vec<Entry>,
    #[serde(default)]
    pub calendars: Vec<crate::chronology::Calendar>,
}
impl Index {
    pub fn tag_index(&self) -> Vec<(String, usize)> {
        let mut counts = BTreeMap::new();
        for (_, path) in self.registry.active_tags() {
            for parent in ancestors(&path) {
                counts.entry(parent.to_owned()).or_insert(0);
            }
        }
        for entry in &self.articles {
            if let Some(data) = &entry.data {
                let unique: BTreeSet<_> = data
                    .tags
                    .iter()
                    .filter_map(|id| self.registry.path(id))
                    .flat_map(ancestors)
                    .collect();
                for path in unique {
                    *counts.entry(path.to_owned()).or_insert(0) += 1;
                }
            }
        }
        counts.into_iter().collect()
    }
}
fn ancestors(path: &str) -> impl Iterator<Item = &str> {
    path.match_indices('/')
        .map(|(i, _)| &path[..i])
        .chain(std::iter::once(path))
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Filter {
    pub tags: BTreeSet<String>,
    pub canon: String,
    pub property: String,
    pub operator: String,
    pub value: String,
    pub sort: String,
    pub descending: bool,
}

fn num_order(a: &Value, b: &Value) -> Option<Ordering> {
    let a = a.as_number()?;
    let b = b.as_number()?;
    let integral = |n: &serde_json::Number| {
        n.as_i64()
            .map(i128::from)
            .or_else(|| n.as_u64().map(i128::from))
    };
    // Do not round large integer operands to f64. JSON integers fit i64/u64.
    let int_float = |i: i128, f: f64| {
        if f >= i128::MAX as f64 {
            return Ordering::Less;
        }
        if f <= i128::MIN as f64 {
            return Ordering::Greater;
        }
        let truncated = f.trunc() as i128;
        i.cmp(&truncated).then_with(|| {
            if f.fract() > 0.0 {
                Ordering::Less
            } else if f.fract() < 0.0 {
                Ordering::Greater
            } else {
                Ordering::Equal
            }
        })
    };
    match (integral(a), integral(b)) {
        (Some(a), Some(b)) => Some(a.cmp(&b)),
        (Some(a), None) => Some(int_float(a, b.as_f64()?)),
        (None, Some(b)) => Some(int_float(b, a.as_f64()?).reverse()),
        _ => a.as_f64()?.partial_cmp(&b.as_f64()?),
    }
}
pub fn anchor_date(calendar: &crate::chronology::Calendar) -> Option<Value> {
    let moment = Moment {
        axis: calendar.axis.clone(),
        tick: calendar.rules.first()?.anchor,
    };
    let date = crate::chronology::CalendarEngine::new(calendar)
        .ok()?
        .civil_at(&moment, None)
        .ok()?;
    serde_json::to_value(DateRef::Civil {
        calendar: calendar.id.clone(),
        date,
    })
    .ok()
}

pub fn date_moment(value: &Value, calendars: &[crate::chronology::Calendar]) -> Option<Moment> {
    match serde_json::from_value::<DateRef>(value.clone()).ok()? {
        DateRef::Moment { moment } => Some(moment),
        DateRef::Civil { calendar, date } => {
            crate::chronology::CalendarEngine::new(calendars.iter().find(|c| c.id == calendar)?)
                .ok()?
                .to_moment(&date)
                .ok()
        }
    }
}
pub fn compare(
    a: &Value,
    b: &Value,
    calendars: &[crate::chronology::Calendar],
) -> Option<Ordering> {
    let kind = a.get("type")?.as_str()?;
    if b.get("type")?.as_str()? != kind {
        return None;
    }
    let a = a.get("value")?;
    let b = b.get("value")?;
    match kind {
        "text" | "article" | "calendar" => {
            Some(a.as_str()?.to_lowercase().cmp(&b.as_str()?.to_lowercase()))
        }
        "number" => num_order(a, b),
        "boolean" => Some(a.as_bool()?.cmp(&b.as_bool()?)),
        "quantity" if a.get("unit") == b.get("unit") => {
            num_order(a.get("amount")?, b.get("amount")?)
        }
        "date" => {
            let a = date_moment(a, calendars)?;
            let b = date_moment(b, calendars)?;
            (a.axis == b.axis).then(|| a.tick.cmp(&b.tick))
        }
        _ => None,
    }
}
fn matches_property(
    data: &ArticleMetadata,
    f: &Filter,
    calendars: &[crate::chronology::Calendar],
    operands: &mut BTreeMap<String, Option<Value>>,
) -> bool {
    if f.property.is_empty() {
        return true;
    }
    let Some(value) = data.properties.get(&f.property) else {
        return f.operator == "missing";
    };
    match f.operator.as_str() {
        "" | "exists" => true,
        "missing" => false,
        "contains" => value
            .get("value")
            .map(|v| v.as_str().map_or_else(|| v.to_string(), str::to_owned))
            .is_some_and(|v| v.to_lowercase().contains(&f.value.to_lowercase())),
        op => {
            let Some(kind) = value.get("type").and_then(Value::as_str) else {
                return false;
            };
            let Some(other) = operands
                .entry(kind.into())
                .or_insert_with(|| property_from_input(kind, &f.value).ok())
                .as_ref()
            else {
                return false;
            };
            match op {
                "eq" => compare(value, other, calendars)
                    .map_or(value.get("value") == other.get("value"), |o| {
                        o == Ordering::Equal
                    }),
                "lt" => compare(value, other, calendars) == Some(Ordering::Less),
                "gt" => compare(value, other, calendars) == Some(Ordering::Greater),
                _ => false,
            }
        }
    }
}
pub fn filtered(ids: &[String], index: &Index, filter: &Filter) -> Vec<String> {
    if filter.tags.is_empty()
        && filter.canon.is_empty()
        && filter.property.is_empty()
        && filter.sort.is_empty()
    {
        return ids.to_vec();
    }
    let entries: BTreeMap<_, _> = index
        .articles
        .iter()
        .map(|e| (e.id.as_str(), e.data.as_ref()))
        .collect();
    let data = |id: &str| entries.get(id).copied().flatten();
    let mut operands = BTreeMap::new();
    let mut result: Vec<_> = ids
        .iter()
        .filter(|id| {
            let Some(data) = data(id) else {
                return filter.tags.is_empty()
                    && filter.canon.is_empty()
                    && filter.property.is_empty();
            };
            filter.tags.iter().all(|wanted| {
                data.tags
                    .iter()
                    .filter_map(|tag| index.registry.path(tag))
                    .any(|path| {
                        path == wanted
                            || path
                                .strip_prefix(wanted)
                                .is_some_and(|s| s.starts_with('/'))
                    })
            }) && (filter.canon.is_empty() || data.canon.as_deref() == Some(filter.canon.as_str()))
                && matches_property(data, filter, &index.calendars, &mut operands)
        })
        .cloned()
        .collect();
    if !filter.sort.is_empty() {
        // Group incomparable values deterministically before comparison, so sorting stays transitive.
        let group = |v: &Value| -> (String, String) {
            let kind = v
                .get("type")
                .and_then(Value::as_str)
                .unwrap_or("")
                .to_owned();
            let value = v.get("value").unwrap_or(&Value::Null);
            let sub = match kind.as_str() {
                "quantity" => value
                    .get("unit")
                    .and_then(Value::as_str)
                    .unwrap_or("")
                    .to_owned(),
                "date" => date_moment(value, &index.calendars)
                    .map_or_else(|| "~unresolved".into(), |m| m.axis),
                _ => String::new(),
            };
            (kind, sub)
        };
        result.sort_by(|a, b| {
            match (
                data(a).and_then(|d| d.properties.get(&filter.sort)),
                data(b).and_then(|d| d.properties.get(&filter.sort)),
            ) {
                (Some(x), Some(y)) => {
                    let order = group(x).cmp(&group(y)).then_with(|| {
                        compare(x, y, &index.calendars)
                            .unwrap_or_else(|| x.to_string().cmp(&y.to_string()))
                    });
                    (if filter.descending {
                        order.reverse()
                    } else {
                        order
                    })
                    .then_with(|| a.cmp(b))
                }
                (Some(_), None) => Ordering::Less,
                (None, Some(_)) => Ordering::Greater,
                _ => a.cmp(b),
            }
        });
    }
    result
}
