use std::collections::{BTreeMap, BTreeSet, VecDeque};

use serde::{Deserialize, Serialize};

use super::{Calendar, CalendarEngine, CivilDate, Moment, Tick, TICK_LIMIT};
use crate::{atlas::stable_id, valid_id};

pub const SCHEMA: u32 = 1;
pub const MAX_EVENTS: usize = 50_000;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Chronology {
    pub version: u32,
    #[serde(default)]
    pub calendars: Vec<Calendar>,
    #[serde(default)]
    pub categories: Vec<Category>,
    #[serde(default)]
    pub events: Vec<Event>,
    #[serde(default)]
    pub geography: Vec<HistoricalState>,
}

impl Default for Chronology {
    fn default() -> Self {
        Self {
            version: SCHEMA,
            calendars: Vec::new(),
            categories: Vec::new(),
            events: Vec::new(),
            geography: Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Category {
    pub id: String,
    pub name: String,
    pub color: String,
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Canon {
    #[default]
    Canonical,
    Disputed,
    Hypothetical,
    NonCanonical,
}

impl Canon {
    pub fn label(self) -> &'static str {
        match self {
            Self::Canonical => "Canonical",
            Self::Disputed => "Disputed",
            Self::Hypothetical => "Hypothetical",
            Self::NonCanonical => "Non-canonical",
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum DateRef {
    Moment { moment: Moment },
    Civil { calendar: String, date: CivilDate },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Evidence {
    Unknown,
    Exact {
        date: DateRef,
    },
    Approximate {
        earliest: Box<DateRef>,
        latest: Box<DateRef>,
        label: String,
    },
    Range {
        earliest: Box<DateRef>,
        latest: Box<DateRef>,
    },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum Occurrence {
    Instant { at: Evidence },
    Span { start: Evidence, end: Evidence },
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Event {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub description: String,
    pub axis: String,
    pub occurrence: Occurrence,
    #[serde(default)]
    pub canon: Canon,
    #[serde(default)]
    pub track: String,
    #[serde(default)]
    pub category: Option<String>,
    #[serde(default)]
    pub color: Option<String>,
    #[serde(default)]
    pub participants: Vec<String>,
    #[serde(default)]
    pub locations: Vec<String>,
    #[serde(default)]
    pub articles: Vec<String>,
    #[serde(default)]
    pub atlas: Vec<AtlasTarget>,
    #[serde(default)]
    pub parent: Option<String>,
    #[serde(default)]
    pub relations: Vec<Relation>,
    #[serde(default)]
    pub notes: String,
    #[serde(default)]
    pub sources: Vec<String>,
    /// An explicit fictional convention permitting a reversed or cyclic chronology.
    #[serde(default)]
    pub exception: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RelationKind {
    DependsOn,
    CausedBy,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Relation {
    /// ID of the prerequisite or cause.
    pub event: String,
    pub kind: RelationKind,
    /// If present, asserts that the other event must end before this starts (equality allowed).
    #[serde(default)]
    pub requires_precedence: bool,
    #[serde(default)]
    pub exception: String,
}

#[derive(Clone, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum AtlasTarget {
    Era {
        map: String,
        era: String,
    },
    Layer {
        map: String,
        era: String,
        layer: String,
    },
    Feature {
        map: String,
        era: String,
        feature: String,
    },
}

impl AtlasTarget {
    pub fn map_id(&self) -> &str {
        match self {
            Self::Era { map, .. } | Self::Layer { map, .. } | Self::Feature { map, .. } => map,
        }
    }

    pub fn era_id(&self) -> &str {
        match self {
            Self::Era { era, .. } | Self::Layer { era, .. } | Self::Feature { era, .. } => era,
        }
    }

    pub fn exists_in(&self, map: &crate::atlas::MapDoc) -> bool {
        self.map_id() == map.id
            && map
                .eras
                .iter()
                .find(|e| e.id == self.era_id())
                .is_some_and(|era| match self {
                    Self::Era { .. } => true,
                    Self::Layer { layer, .. } => {
                        era.layers.iter().any(|candidate| candidate.id == *layer)
                    }
                    Self::Feature { feature, .. } => era.features.contains_key(feature),
                })
    }

    fn valid(&self) -> bool {
        stable_id(self.map_id())
            && valid_id(self.era_id())
            && match self {
                Self::Era { .. } => true,
                Self::Layer { layer, .. } => valid_id(layer),
                Self::Feature { feature, .. } => valid_id(feature),
            }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct HistoricalState {
    pub id: String,
    pub target: AtlasTarget,
    pub axis: String,
    /// Inclusive. None means valid indefinitely into the past.
    pub from: Option<DateRef>,
    /// Exclusive. None means valid indefinitely into the future.
    pub until: Option<DateRef>,
    #[serde(default)]
    pub name: String,
    #[serde(default)]
    pub owner: String,
    #[serde(default)]
    pub condition: String,
    #[serde(default)]
    pub events: Vec<String>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bounds {
    pub earliest: Tick,
    pub latest: Tick,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Timing {
    pub start: Option<Bounds>,
    pub end: Option<Bounds>,
    pub instant: bool,
    pub uncertain: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Overlap {
    None,
    Possible,
    Definite,
    Unknown,
}

impl Timing {
    pub fn overlap(self, other: Self) -> Overlap {
        if strictly_before(self.end, self.start) || strictly_before(other.end, other.start) {
            return Overlap::Unknown;
        }
        if strictly_before(self.end, other.start) || strictly_before(other.end, self.start) {
            Overlap::None
        } else if self.instant && other.instant {
            match (self.start, other.start) {
                (Some(a), Some(b)) if a.earliest == a.latest && a == b => Overlap::Definite,
                (Some(_), Some(_)) => Overlap::Possible,
                _ => Overlap::Unknown,
            }
        } else if always_before(self.start, other.end) && always_before(other.start, self.end) {
            Overlap::Definite
        } else if [self.start, self.end, other.start, other.end].contains(&None) {
            Overlap::Unknown
        } else {
            Overlap::Possible
        }
    }

    pub fn duration_bounds(self) -> Option<(i128, i128)> {
        if self.instant {
            return Some((0, 0));
        }
        let (start, end) = (self.start?, self.end?);
        (start.earliest <= end.latest).then(|| {
            (
                (end.earliest.get() - start.latest.get()).max(0),
                end.latest.get() - start.earliest.get(),
            )
        })
    }

    fn extent(self) -> Option<(i128, i128)> {
        if self.start.is_none() && self.end.is_none() {
            return None;
        }
        Some((
            self.start.map_or(-TICK_LIMIT, |b| b.earliest.get()),
            self.end.map_or(TICK_LIMIT, |b| b.latest.get()),
        ))
    }
}

fn strictly_before(left: Option<Bounds>, right: Option<Bounds>) -> bool {
    matches!((left, right), (Some(a), Some(b)) if a.latest < b.earliest)
}

fn always_before(left: Option<Bounds>, right: Option<Bounds>) -> bool {
    matches!((left, right), (Some(a), Some(b)) if a.latest <= b.earliest)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Severity {
    Contradiction,
    Uncertain,
    Incomplete,
    Exception,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Diagnostic {
    pub event: String,
    pub related: Option<String>,
    pub severity: Severity,
    pub message: &'static str,
}

pub struct ChronologyEngine<'a> {
    calendar: BTreeMap<&'a str, CalendarEngine<'a>>,
    events: BTreeMap<&'a str, (&'a Event, Timing)>,
    geography: Vec<(&'a HistoricalState, i128, i128)>,
}

fn named(value: &str) -> bool {
    !value.trim().is_empty() && value.len() <= 160
}

fn color(value: &str) -> bool {
    value.len() == 7
        && value.starts_with('#')
        && value.as_bytes()[1..].iter().all(u8::is_ascii_hexdigit)
}

fn unique_insert<'a>(ids: &mut BTreeSet<&'a str>, id: &'a str) -> Result<(), String> {
    if !valid_id(id) || !ids.insert(id) {
        return Err(format!("Invalid or duplicate chronology ID: {id}"));
    }
    Ok(())
}

impl<'a> ChronologyEngine<'a> {
    pub fn new(doc: &'a Chronology) -> Result<Self, String> {
        if doc.version != SCHEMA
            || doc.calendars.len() > 128
            || doc.categories.len() > 256
            || doc.events.len() > MAX_EVENTS
            || doc.geography.len() > MAX_EVENTS
        {
            return Err("Unsupported chronology version or record count.".into());
        }
        let mut engine = Self {
            calendar: BTreeMap::new(),
            events: BTreeMap::new(),
            geography: Vec::new(),
        };
        let mut ids = BTreeSet::new();
        for calendar in &doc.calendars {
            unique_insert(&mut ids, &calendar.id)?;
            engine
                .calendar
                .insert(&calendar.id, CalendarEngine::new(calendar)?);
        }
        ids.clear();
        for category in &doc.categories {
            unique_insert(&mut ids, &category.id)?;
            if !named(&category.name) || !color(&category.color) {
                return Err("Categories require a name and a #RRGGBB color.".into());
            }
        }
        let categories = std::mem::take(&mut ids);
        for event in &doc.events {
            unique_insert(&mut ids, &event.id)?;
            if !named(&event.title)
                || !valid_id(&event.axis)
                || event.track.len() > 160
                || event
                    .category
                    .as_deref()
                    .is_some_and(|c| !categories.contains(c))
                || event.color.as_deref().is_some_and(|c| !color(c))
                || event.articles.iter().any(|id| !stable_id(id))
                || event.atlas.iter().any(|target| !target.valid())
                || event.parent.as_deref().is_some_and(|id| !valid_id(id))
                || event.relations.iter().any(|r| !valid_id(&r.event))
            {
                return Err(format!(
                    "Event {} has invalid metadata or references.",
                    event.id
                ));
            }
            let timing = engine
                .timing(event)
                .map_err(|err| format!("Event {}: {err}", event.id))?;
            engine.events.insert(&event.id, (event, timing));
        }
        ids.clear();
        for state in &doc.geography {
            unique_insert(&mut ids, &state.id)?;
            if !valid_id(&state.axis)
                || !state.target.valid()
                || state.events.iter().any(|id| !valid_id(id))
            {
                return Err(format!("Invalid historical atlas state: {}.", state.id));
            }
            let from = state
                .from
                .as_ref()
                .map(|d| engine.tick_on(d, &state.axis))
                .transpose()?;
            let until = state
                .until
                .as_ref()
                .map(|d| engine.tick_on(d, &state.axis))
                .transpose()?;
            let interval = (
                from.map_or(-TICK_LIMIT, Tick::get),
                until.map_or(TICK_LIMIT + 1, Tick::get),
            );
            if interval.0 >= interval.1 {
                return Err(format!(
                    "Atlas validity must end after it starts: {}.",
                    state.id
                ));
            }
            engine.geography.push((state, interval.0, interval.1));
        }
        engine.geography.sort_by(|a, b| {
            (a.0.target.map_id(), &a.0.target, &a.0.axis, a.1).cmp(&(
                b.0.target.map_id(),
                &b.0.target,
                &b.0.axis,
                b.1,
            ))
        });
        if engine.geography.windows(2).any(|w| {
            w[0].0.target == w[1].0.target && w[0].0.axis == w[1].0.axis && w[0].2 > w[1].1
        }) {
            return Err(
                "Historical records for the same atlas target and axis cannot overlap.".into(),
            );
        }
        Ok(engine)
    }

    pub fn calendar(&self, id: &str) -> Result<&CalendarEngine<'a>, String> {
        self.calendar
            .get(id)
            .ok_or_else(|| format!("Unknown calendar: {id}."))
    }

    pub fn resolve(&self, date: &DateRef) -> Result<Moment, String> {
        match date {
            DateRef::Civil { calendar, date } => self.calendar(calendar)?.to_moment(date),
            DateRef::Moment { moment } if valid_id(&moment.axis) => Ok(moment.clone()),
            _ => Err("Invalid temporal axis.".into()),
        }
    }

    pub fn convert(
        &self,
        date: &DateRef,
        target: &str,
        era: Option<&str>,
    ) -> Result<CivilDate, String> {
        self.calendar(target)?.civil_at(&self.resolve(date)?, era)
    }

    pub fn overlap(&self, a: &str, b: &str) -> Result<Overlap, String> {
        let (a, ta) = self.events.get(a).ok_or("Unknown first event.")?;
        let (b, tb) = self.events.get(b).ok_or("Unknown second event.")?;
        if a.axis != b.axis {
            return Err("These events have no defined temporal relationship.".into());
        }
        Ok(ta.overlap(*tb))
    }

    fn tick_on(&self, date: &DateRef, axis: &str) -> Result<Tick, String> {
        let moment = self.resolve(date)?;
        if moment.axis != axis {
            return Err("Date and record use unrelated temporal axes.".into());
        }
        Ok(moment.tick)
    }

    fn evidence(&self, evidence: &Evidence, axis: &str) -> Result<Option<Bounds>, String> {
        let (earliest, latest) = match evidence {
            Evidence::Unknown => return Ok(None),
            Evidence::Exact { date } => (date, date),
            Evidence::Approximate {
                earliest,
                latest,
                label,
            } => {
                if !named(label) {
                    return Err("Approximate dates require an evidence label.".into());
                }
                (earliest.as_ref(), latest.as_ref())
            }
            Evidence::Range { earliest, latest } => (earliest.as_ref(), latest.as_ref()),
        };
        let bounds = Bounds {
            earliest: self.tick_on(earliest, axis)?,
            latest: self.tick_on(latest, axis)?,
        };
        if bounds.earliest > bounds.latest {
            return Err("The earliest evidence date exceeds the latest.".into());
        }
        Ok(Some(bounds))
    }

    pub fn timing(&self, event: &Event) -> Result<Timing, String> {
        match &event.occurrence {
            Occurrence::Instant { at } => {
                let bounds = self.evidence(at, &event.axis)?;
                Ok(Timing {
                    start: bounds,
                    end: bounds,
                    instant: true,
                    uncertain: !matches!(at, Evidence::Exact { .. }),
                })
            }
            Occurrence::Span { start, end } => Ok(Timing {
                start: self.evidence(start, &event.axis)?,
                end: self.evidence(end, &event.axis)?,
                instant: false,
                uncertain: !matches!(
                    (start, end),
                    (Evidence::Exact { .. }, Evidence::Exact { .. })
                ),
            }),
        }
    }

    pub fn diagnostics(&self) -> Vec<Diagnostic> {
        let mut result = Vec::new();
        for (event, timing) in self.events.values() {
            let mut report = |severity, related: Option<&str>, message| {
                result.push(Diagnostic {
                    event: event.id.clone(),
                    related: related.map(str::to_owned),
                    severity,
                    message,
                })
            };
            let exception = |severity| {
                if event.exception.trim().is_empty() {
                    severity
                } else {
                    Severity::Exception
                }
            };
            if !timing.instant {
                if strictly_before(timing.end, timing.start) {
                    report(
                        exception(Severity::Contradiction),
                        None,
                        "Event ends before it starts.",
                    );
                } else if timing.start.is_none() || timing.end.is_none() {
                    report(Severity::Incomplete, None, "Event has an unknown endpoint.");
                } else if !always_before(timing.start, timing.end) {
                    report(
                        Severity::Uncertain,
                        None,
                        "Some possible end dates precede the start.",
                    );
                }
            } else if timing.start.is_none() {
                report(Severity::Incomplete, None, "Instant has no known date.");
            }
            if let Some(parent) = &event.parent {
                match self.events.get(parent.as_str()) {
                    Some((p, pt)) if p.axis == event.axis => {
                        // An uncertain instant still occupies exactly one tick.
                        if (pt.instant && strictly_before(timing.start, timing.end))
                            || strictly_before(timing.start, pt.start)
                            || strictly_before(pt.end, timing.end)
                        {
                            report(
                                exception(Severity::Contradiction),
                                Some(parent),
                                "Subordinate event extends beyond its parent.",
                            );
                        } else if [pt.start, pt.end, timing.start, timing.end].contains(&None) {
                            report(
                                Severity::Incomplete,
                                Some(parent),
                                "Parent containment has an unknown endpoint.",
                            );
                        } else if !always_before(pt.start, timing.start)
                            || !always_before(timing.end, pt.end)
                        {
                            report(
                                Severity::Uncertain,
                                Some(parent),
                                "Parent containment is uncertain.",
                            );
                        }
                    }
                    _ => report(
                        Severity::Incomplete,
                        Some(parent),
                        "Parent is missing or uses an unrelated axis.",
                    ),
                }
            }
            for relation in &event.relations {
                let Some((other, ot)) = self.events.get(relation.event.as_str()) else {
                    report(
                        Severity::Incomplete,
                        Some(&relation.event),
                        "Related event is missing.",
                    );
                    continue;
                };
                if !relation.requires_precedence {
                    continue;
                }
                let severity =
                    if other.axis != event.axis || ot.end.is_none() || timing.start.is_none() {
                        Severity::Incomplete
                    } else if strictly_before(timing.start, ot.end) {
                        if relation.exception.trim().is_empty() {
                            exception(Severity::Contradiction)
                        } else {
                            Severity::Exception
                        }
                    } else if always_before(ot.end, timing.start) {
                        continue;
                    } else {
                        Severity::Uncertain
                    };
                report(
                    severity,
                    Some(&relation.event),
                    "The stated precedence is unresolved or violated.",
                );
            }
        }
        for (state, _, _) in &self.geography {
            for id in &state.events {
                if !self.events.contains_key(id.as_str()) {
                    result.push(Diagnostic {
                        event: id.clone(),
                        related: Some(state.id.clone()),
                        severity: Severity::Incomplete,
                        message: "Atlas validity references a missing event.",
                    });
                }
            }
        }
        let causal_cycle = self.has_cycle(false, false);
        for (parent, cycle) in [(true, self.has_cycle(true, false)), (false, causal_cycle)] {
            if cycle {
                result.push(Diagnostic {
                    event: String::new(), related: None, severity: Severity::Contradiction,
                    message: if parent { "Parent relationships contain a cycle." } else { "Causal or dependency relationships contain a cycle without a documented exception." },
                });
            }
        }
        if !causal_cycle && self.has_cycle(false, true) {
            result.push(Diagnostic {
                event: String::new(),
                related: None,
                severity: Severity::Exception,
                message: "A causal or dependency cycle includes a documented fictional exception.",
            });
        }
        result
    }

    fn has_cycle(&self, parent: bool, include_exceptions: bool) -> bool {
        let mut incoming: BTreeMap<&str, usize> = self.events.keys().map(|&id| (id, 0)).collect();
        let mut outgoing = BTreeMap::<&str, Vec<&str>>::new();
        for (event, _) in self.events.values() {
            let targets: Vec<_> = if parent {
                event.parent.iter().map(String::as_str).collect()
            } else if include_exceptions || event.exception.trim().is_empty() {
                event
                    .relations
                    .iter()
                    .filter(|relation| include_exceptions || relation.exception.trim().is_empty())
                    .map(|r| r.event.as_str())
                    .collect()
            } else {
                Vec::new()
            };
            for target in targets {
                if let Some(count) = incoming.get_mut(target) {
                    *count += 1;
                    outgoing.entry(&event.id).or_default().push(target);
                }
            }
        }
        let mut queue: VecDeque<_> = incoming
            .iter()
            .filter_map(|(&id, &count)| (count == 0).then_some(id))
            .collect();
        let mut visited = 0;
        while let Some(id) = queue.pop_front() {
            visited += 1;
            for target in outgoing.get(id).into_iter().flatten() {
                let count = incoming.get_mut(target).unwrap();
                *count -= 1;
                if *count == 0 {
                    queue.push_back(target);
                }
            }
        }
        visited != incoming.len()
    }

    fn map_history(&self, map: &str) -> &[(&'a HistoricalState, i128, i128)] {
        let start = self
            .geography
            .partition_point(|r| r.0.target.map_id() < map);
        let end = start + self.geography[start..].partition_point(|r| r.0.target.map_id() == map);
        &self.geography[start..end]
    }

    pub fn atlas_at(&self, map: &str, moment: &Moment) -> AtlasHistory<'a> {
        history_at(self.map_history(map).iter().copied(), moment)
    }

    /// Copy only this map's dated records so repeated scrubbing does not
    /// revalidate the chronology or resolve civil dates for unrelated maps.
    pub fn atlas_index(&self, map: &str) -> HistoricalIndex {
        let mut index = HistoricalIndex::default();
        for &(state, from, until) in self.map_history(map) {
            index
                .axes
                .entry(state.axis.clone())
                .or_default()
                .entry(state.target.clone())
                .or_default()
                .push((state.clone(), from, until));
        }
        index
    }

    pub fn timeline(&self, axis: &str) -> TimelineIndex {
        let mut items = Vec::new();
        let mut undated = Vec::new();
        let mut extent = None::<(i128, i128)>;
        for (event, timing) in self.events.values().filter(|(e, _)| e.axis == axis) {
            if let Some((start, end)) = timing.extent().filter(|(start, end)| start <= end) {
                for bound in [timing.start, timing.end].into_iter().flatten() {
                    let (low, high) = (bound.earliest.get(), bound.latest.get());
                    extent = Some(extent.map_or((low, high), |(a, b)| (a.min(low), b.max(high))));
                }
                items.push(TimelineItem {
                    id: event.id.clone(),
                    start,
                    end,
                    timing: *timing,
                });
            } else {
                undated.push(event.id.clone());
            }
        }
        items.sort_unstable_by(|a, b| (a.start, a.end, &a.id).cmp(&(b.start, b.end, &b.id)));
        let leaf = items.len().next_power_of_two();
        let mut ends = vec![-TICK_LIMIT - 1; leaf * 2];
        for (index, item) in items.iter().enumerate() {
            ends[leaf + index] = item.end;
        }
        for index in (1..leaf).rev() {
            ends[index] = ends[index * 2].max(ends[index * 2 + 1]);
        }
        TimelineIndex {
            items,
            undated,
            extent,
            ends,
            leaf,
        }
    }
}

type TargetHistory = BTreeMap<AtlasTarget, Vec<(HistoricalState, i128, i128)>>;

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct HistoricalIndex {
    axes: BTreeMap<String, TargetHistory>,
}

impl HistoricalIndex {
    pub fn at(&self, moment: &Moment) -> AtlasHistory<'_> {
        let mut history = AtlasHistory::default();
        let tick = moment.tick.get();
        if let Some(targets) = self.axes.get(&moment.axis) {
            for (target, records) in targets {
                // Validation sorted each series and ruled out overlapping intervals.
                let end = records.partition_point(|(_, from, _)| *from <= tick);
                let active = records[..end]
                    .last()
                    .filter(|(_, _, until)| tick < *until)
                    .map(|(state, _, _)| state);
                history.targets.insert(target, active);
            }
        }
        history
    }
}

fn history_at<'a>(
    entries: impl Iterator<Item = (&'a HistoricalState, i128, i128)>,
    moment: &Moment,
) -> AtlasHistory<'a> {
    let mut history = AtlasHistory::default();
    for (state, from, until) in entries {
        if state.axis == moment.axis {
            history.targets.entry(&state.target).or_insert(None);
            if (from..until).contains(&moment.tick.get()) {
                history.targets.insert(&state.target, Some(state));
            }
        }
    }
    history
}

#[derive(Default)]
pub struct AtlasHistory<'a> {
    targets: BTreeMap<&'a AtlasTarget, Option<&'a HistoricalState>>,
}

impl<'a> AtlasHistory<'a> {
    pub fn visible(&self, target: &AtlasTarget) -> bool {
        self.targets.get(target).is_none_or(Option::is_some)
    }

    pub fn active(&self) -> impl Iterator<Item = &'a HistoricalState> + '_ {
        self.targets.values().filter_map(|state| *state)
    }

    pub fn inactive(&self) -> impl Iterator<Item = &'a AtlasTarget> + '_ {
        self.targets
            .iter()
            .filter_map(|(&target, state)| state.is_none().then_some(target))
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TimelineItem {
    pub id: String,
    pub start: i128,
    pub end: i128,
    pub timing: Timing,
}

#[derive(PartialEq, Eq)]
pub struct TimelineIndex {
    items: Vec<TimelineItem>,
    undated: Vec<String>,
    extent: Option<(i128, i128)>,
    ends: Vec<i128>,
    leaf: usize,
}

impl TimelineIndex {
    pub fn extent(&self) -> Option<(i128, i128)> {
        self.extent
    }

    pub fn undated(&self) -> &[String] {
        &self.undated
    }

    pub fn query(
        &self,
        start: Tick,
        end: Tick,
        offset: usize,
        limit: usize,
        mut accepts: impl FnMut(&str) -> bool,
    ) -> Vec<&TimelineItem> {
        if start > end || limit == 0 {
            return Vec::new();
        }
        let max_index = self.items.partition_point(|i| i.start <= end.get());
        let mut remaining = offset;
        let mut output = Vec::new();
        let mut stack = vec![(1, 0, self.leaf)];
        while let Some((node, left, right)) = stack.pop() {
            if left >= max_index || self.ends[node] < start.get() {
                continue;
            }
            if right - left == 1 {
                let item = &self.items[left];
                if accepts(&item.id) {
                    if remaining == 0 {
                        output.push(item);
                        if output.len() == limit {
                            break;
                        }
                    } else {
                        remaining -= 1;
                    }
                }
                continue;
            }
            let mid = left + (right - left) / 2;
            stack.push((node * 2 + 1, mid, right));
            stack.push((node * 2, left, mid));
        }
        output
    }
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum ChronologyEdit {
    Event { event: Box<Event> },
    Calendar { calendar: Calendar },
    Category { category: Category },
    Geography { state: Box<HistoricalState> },
    Remove { collection: Collection, id: String },
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Collection {
    Event,
    Calendar,
    Category,
    Geography,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ChronologyAction {
    Save,
    Undo,
    Redo,
    Discard,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct OpenChronology {
    pub document: Chronology,
    pub token: String,
    pub dirty: bool,
    pub conflict: bool,
    pub can_undo: bool,
    pub can_redo: bool,
}
