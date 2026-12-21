use leptos::prelude::*;
use loreforge_core::chronology::{
    Calendar, Category, ChronologyEdit, ChronologyEngine, CivilDate, Collection, DateRef, Event,
    Evidence, HistoricalState, Moment, Occurrence, Rule, Segment, SegmentKind,
};
use serde::{de::DeserializeOwned, Serialize};

use super::ChronologyState;

fn date_reference(input: &str) -> Result<DateRef, String> {
    let input = input.trim();
    if let Some((axis, tick)) = input.split_once('@') {
        return Ok(DateRef::Moment {
            moment: Moment {
                axis: axis.into(),
                tick: tick.parse()?,
            },
        });
    }
    let parts: Vec<_> = input.split('/').collect();
    let (calendar, rule, era, year, day, time) = match parts.as_slice() {
        [calendar, rule, year, day, time] => (*calendar, *rule, None, *year, *day, *time),
        [calendar, rule, era, year, day, time] => {
            (*calendar, *rule, Some((*era).into()), *year, *day, *time)
        }
        _ => return Err("Use axis@tick or calendar/rule/[era/]year/day/tick-of-day.".into()),
    };
    Ok(DateRef::Civil {
        calendar: calendar.into(),
        date: CivilDate {
            rule: rule.into(),
            era,
            year: year.parse().map_err(|_| "Invalid year.")?,
            day: day.parse().map_err(|_| "Invalid ordinal day.")?,
            time: time.parse().map_err(|_| "Invalid tick of day.")?,
        },
    })
}

fn source(evidence: &Evidence) -> String {
    let date = |date: &DateRef| match date {
        DateRef::Moment { moment } => format!("{}@{}", moment.axis, moment.tick),
        DateRef::Civil { calendar, date } => format!(
            "{calendar}/{}/{}{}/{}/{}",
            date.rule,
            date.era
                .as_ref()
                .map(|era| format!("{era}/"))
                .unwrap_or_default(),
            date.year,
            date.day,
            date.time
        ),
    };
    match evidence {
        Evidence::Unknown => String::new(),
        Evidence::Exact { date: value } => date(value),
        Evidence::Range { earliest, latest } => format!("{} .. {}", date(earliest), date(latest)),
        Evidence::Approximate {
            earliest,
            latest,
            label,
        } => format!("{} .. {} ~ {label}", date(earliest), date(latest)),
    }
}

pub(super) fn describe_date(evidence: &Evidence) -> String {
    match evidence {
        Evidence::Unknown => "Unknown".into(),
        Evidence::Exact { .. } => source(evidence),
        Evidence::Range { .. } => format!("Range {}", source(evidence)),
        Evidence::Approximate { .. } => format!("Approximate {}", source(evidence)),
    }
}

fn evidence(value: &str) -> Result<Evidence, String> {
    let value = value.trim();
    if value.is_empty() {
        return Ok(Evidence::Unknown);
    }
    if let Some((low, high)) = value.split_once("..") {
        if let Some((high, label)) = high.split_once('~') {
            return Ok(Evidence::Approximate {
                earliest: Box::new(date_reference(low)?),
                latest: Box::new(date_reference(high)?),
                label: label.trim().into(),
            });
        }
        return Ok(Evidence::Range {
            earliest: Box::new(date_reference(low)?),
            latest: Box::new(date_reference(high)?),
        });
    }
    Ok(Evidence::Exact {
        date: date_reference(value)?,
    })
}

fn empty_event(axis: String) -> Event {
    Event {
        id: String::new(),
        title: String::new(),
        description: String::new(),
        axis,
        occurrence: Occurrence::Instant {
            at: Evidence::Unknown,
        },
        canon: Default::default(),
        track: String::new(),
        category: None,
        color: None,
        participants: Vec::new(),
        locations: Vec::new(),
        articles: Vec::new(),
        atlas: Vec::new(),
        parent: None,
        relations: Vec::new(),
        notes: String::new(),
        sources: Vec::new(),
        exception: String::new(),
    }
}

fn example_calendar(axis: String) -> Calendar {
    Calendar {
        id: "civil".into(),
        name: "Civil calendar".into(),
        axis,
        year_zero: true,
        eras: Vec::new(),
        rules: vec![Rule {
            id: "original".into(),
            anchor: Default::default(),
            anchor_year: 0,
            anchor_day: 1,
            ticks_per_day: 1,
            clock: Vec::new(),
            weekdays: Vec::new(),
            anchor_weekday: 0,
            patterns: vec![vec![Segment {
                name: "Year".into(),
                kind: SegmentKind::Days,
                days: 300,
                advances_week: false,
            }]],
            cycle: vec![0],
            overrides: Vec::new(),
        }],
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Record {
    Event,
    Calendar,
    Category,
    Geography,
}

impl Record {
    fn collection(self) -> Collection {
        match self {
            Self::Event => Collection::Event,
            Self::Calendar => Collection::Calendar,
            Self::Category => Collection::Category,
            Self::Geography => Collection::Geography,
        }
    }
}

fn pretty(value: &impl Serialize) -> String {
    serde_json::to_string_pretty(value).expect("chronology values serialize to JSON")
}

fn parsed<T: DeserializeOwned>(value: &str) -> Result<T, String> {
    serde_json::from_str(value).map_err(|e| e.to_string())
}

#[derive(Clone, Copy)]
struct QuickEvent {
    title: RwSignal<String>,
    body: RwSignal<String>,
    axis: RwSignal<String>,
    track: RwSignal<String>,
    category: RwSignal<String>,
    color: RwSignal<String>,
    canon: RwSignal<String>,
    start: RwSignal<String>,
    end: RwSignal<String>,
    span: RwSignal<bool>,
}

impl QuickEvent {
    fn new() -> Self {
        Self {
            title: RwSignal::new(String::new()),
            body: RwSignal::new(String::new()),
            axis: RwSignal::new(String::new()),
            track: RwSignal::new(String::new()),
            category: RwSignal::new(String::new()),
            color: RwSignal::new(String::new()),
            canon: RwSignal::new(String::new()),
            start: RwSignal::new(String::new()),
            end: RwSignal::new(String::new()),
            span: RwSignal::new(false),
        }
    }

    fn load(self, event: &Event) {
        self.title.set(event.title.clone());
        self.body.set(event.description.clone());
        self.axis.set(event.axis.clone());
        self.track.set(event.track.clone());
        self.category
            .set(event.category.clone().unwrap_or_default());
        self.color.set(event.color.clone().unwrap_or_default());
        self.canon.set(event.canon.label().into());
        match &event.occurrence {
            Occurrence::Instant { at } => {
                self.span.set(false);
                self.start.set(source(at));
                self.end.set(String::new());
            }
            Occurrence::Span { start, end } => {
                self.span.set(true);
                self.start.set(source(start));
                self.end.set(source(end));
            }
        }
    }

    fn apply(self, mut event: Event) -> Result<Event, String> {
        use loreforge_core::chronology::Canon;
        event.title = self.title.get_untracked();
        event.description = self.body.get_untracked();
        event.axis = self.axis.get_untracked().trim().into();
        event.track = self.track.get_untracked();
        let category = self.category.get_untracked();
        event.category = (!category.is_empty()).then_some(category);
        let color = self.color.get_untracked();
        event.color = (!color.is_empty()).then_some(color);
        event.canon = match self.canon.get_untracked().as_str() {
            "Disputed" => Canon::Disputed,
            "Hypothetical" => Canon::Hypothetical,
            "Non-canonical" => Canon::NonCanonical,
            _ => Canon::Canonical,
        };
        let start = evidence(&self.start.get_untracked())?;
        event.occurrence = if self.span.get_untracked() {
            Occurrence::Span {
                start,
                end: evidence(&self.end.get_untracked())?,
            }
        } else {
            Occurrence::Instant { at: start }
        };
        Ok(event)
    }
}

#[component]
pub(super) fn RecordEditor(
    state: ChronologyState,
    selected: Signal<Option<Event>>,
) -> impl IntoView {
    let records_open = expect_context::<crate::panels::Panels>()
        .sections
        .timeline_records;
    let kind = RwSignal::new(None::<Record>);
    let data = RwSignal::new(String::new());
    let identity = RwSignal::new(String::new());
    let quick = QuickEvent::new();
    let advanced = RwSignal::new(false);
    let slug = RwSignal::new(String::new());
    let filter = RwSignal::new(String::new());
    let removing = RwSignal::new(false);
    let record_page = RwSignal::new(0_usize);
    let has_more = RwSignal::new(false);
    Effect::new(move |_| {
        filter.track();
        state.open.track();
        record_page.set(0);
    });
    let epoch = RwSignal::new(None);
    let close = move || {
        kind.set(None);
        data.set(String::new());
        identity.set(String::new());
        removing.set(false);
        advanced.set(false);
        slug.set(String::new());
        state.editor.chronology_at_risk.set(false);
    };
    let begin = move |record, value, id| {
        data.set(value);
        identity.set(id);
        kind.set(Some(record));
        advanced.set(record != Record::Event);
        removing.set(false);
        state.editor.chronology_at_risk.set(true);
    };
    Effect::new(move |_| {
        let revision = state.editor.atlas_epoch.get();
        if epoch.get_untracked() != Some(revision) {
            epoch.set(Some(revision));
            close();
        }
    });
    Effect::new(move |_| {
        if let Some(history) = state.prefill.get() {
            state.prefill.set(None);
            begin(Record::Geography, pretty(&history), history.id);
        }
    });
    let conflicted = move || {
        state
            .open
            .with(|open| open.as_ref().is_some_and(|o| o.conflict))
    };
    let save = move || {
        let Some(record) = kind.get_untracked() else {
            return;
        };
        let raw = data.get_untracked();
        let old_id = identity.get_untracked();
        let edit = match record {
            Record::Event => parsed::<Event>(&raw)
                .and_then(|event| {
                    if advanced.get_untracked() {
                        Ok(event)
                    } else {
                        quick.apply(event)
                    }
                })
                .and_then(|event| {
                    enforce_id(&old_id, &event.id).map(|()| ChronologyEdit::Event {
                        event: Box::new(event),
                    })
                }),
            Record::Calendar => parsed::<Calendar>(&raw).and_then(|calendar| {
                enforce_id(&old_id, &calendar.id).map(|()| ChronologyEdit::Calendar { calendar })
            }),
            Record::Category => parsed::<Category>(&raw).and_then(|category| {
                enforce_id(&old_id, &category.id).map(|()| ChronologyEdit::Category { category })
            }),
            Record::Geography => parsed::<HistoricalState>(&raw).and_then(|state| {
                enforce_id(&old_id, &state.id).map(|()| ChronologyEdit::Geography {
                    state: Box::new(state),
                })
            }),
        };
        match edit {
            Ok(edit) => {
                let duplicate = old_id.is_empty()
                    && state.open.with_untracked(|open| {
                        open.as_ref().is_some_and(|open| match &edit {
                            ChronologyEdit::Event { event } => {
                                open.document.events.iter().any(|e| e.id == event.id)
                            }
                            ChronologyEdit::Calendar { calendar } => {
                                open.document.calendars.iter().any(|c| c.id == calendar.id)
                            }
                            ChronologyEdit::Category { category } => {
                                open.document.categories.iter().any(|c| c.id == category.id)
                            }
                            ChronologyEdit::Geography { state } => {
                                open.document.geography.iter().any(|g| g.id == state.id)
                            }
                            ChronologyEdit::Remove { .. } => false,
                        })
                    });
                if duplicate {
                    state.editor.message.set("This record ID already exists. Edit the existing record or choose an unused ID.".into());
                } else {
                    state.edit(edit, close);
                }
            }
            Err(error) => state.editor.message.set(error),
        }
    };
    let switch_mode = move || {
        let event = parsed::<Event>(&data.get_untracked());
        let result = if advanced.get_untracked() {
            event.map(|event| {
                quick.load(&event);
                advanced.set(false);
            })
        } else {
            event.and_then(|event| quick.apply(event)).map(|event| {
                data.set(pretty(&event));
                advanced.set(true);
            })
        };
        if let Err(error) = result {
            state.editor.message.set(error);
        }
    };
    let link_article = move || {
        let mut event = match parsed::<Event>(&data.get_untracked()) {
            Ok(event) => event,
            Err(error) => {
                state.editor.message.set(error);
                return;
            }
        };
        let id = slug.get_untracked().trim().to_owned();
        state.editor.run(async move {
            #[derive(Serialize)]
            struct Request<'a> { id: &'a str }
            let stable: String = state.editor.call("atlas_bind_article", Request { id: &id }).await?;
            state.editor.article_bound(&id);
            if !event.articles.contains(&stable) {
                event.articles.push(stable);
            }
            data.set(pretty(&event));
            slug.set(String::new());
            Ok("Linked the article. Save chronology and commit any article identity change with the Wiki.".into())
        });
    };
    view! {
        <section class="chronology-records" aria-label="Chronology records">
            <details class="lf-section" open=move || records_open.get()>
            <summary on:click=move |ev| crate::panels::toggle_section(records_open, &ev)>"Records and calendars"</summary>
            <div class="controls">
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || conflicted() || state.editor.locked() on:click=move |_| {
                    let event = empty_event(state.axis.get_untracked());
                    quick.load(&event);
                    begin(Record::Event, pretty(&event), event.id);
                }>"New event"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || conflicted() || state.editor.locked() || selected.with(Option::is_none)
                    on:click=move |_| if let Some(event) = selected.get_untracked() {
                        quick.load(&event);
                        begin(Record::Event, pretty(&event), event.id);
                    }>"Edit selected event"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || conflicted() || state.editor.locked() on:click=move |_| {
                    let mut calendar = example_calendar(state.axis.get_untracked());
                    if let Some(open) = state.open.get_untracked() {
                        let doc = &open.document;
                        if doc.calendars.iter().any(|c| c.id == calendar.id) {
                            calendar.id.clear();
                        }
                    }
                    begin(Record::Calendar, pretty(&calendar), String::new());
                }>"New calendar"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || conflicted() || state.editor.locked() on:click=move |_| {
                    begin(Record::Category, pretty(&Category { id: String::new(), name: String::new(), color: "#81a6e1".into() }), String::new());
                }>"New category"</button>
            </div>
            <details>
                <summary>"Calendars, categories and atlas history"</summary>
                <label>"Find records" <input class:lf-control=true data-surface="well" prop:value=move || filter.get() on:input=move |ev| filter.set(event_target_value(&ev))/></label>
                <ul>{move || {
                    let filter = filter.with(|s| s.trim().to_lowercase());
                    state.open.with(|open| open.as_ref().map(|open| {
                        let doc = &open.document;
                        let records = doc.calendars.iter().enumerate().map(|(i,c)| (Record::Calendar, &c.id, format!("Calendar · {}", c.name), i))
                            .chain(doc.categories.iter().enumerate().map(|(i,c)| (Record::Category, &c.id, format!("Category · {}", c.name), i)))
                            .chain(doc.geography.iter().enumerate().map(|(i,h)| (Record::Geography, &h.id, format!("Atlas · {} · {} · {}", h.target.era_id(), h.name, h.owner), i)));
                        let mut matches = records.filter(|(_, id, title, _)| id.contains(&filter) || title.to_lowercase().contains(&filter))
                            .skip(record_page.get() * 100);
                        let rows = matches.by_ref().take(100).map(|(record, id, title, index)| {
                                let json = match record {
                                    Record::Calendar => pretty(&doc.calendars[index]),
                                    Record::Category => pretty(&doc.categories[index]),
                                    Record::Geography => pretty(&doc.geography[index]),
                                    Record::Event => unreachable!(),
                                };
                                let id = id.clone();
                                view! { <li><button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || conflicted() || state.editor.locked()
                                    on:click=move |_| begin(record, json.clone(), id.clone())>{title}</button></li> }
                            }).collect_view();
                        has_more.set(matches.next().is_some());
                        rows
                    }))
                }}</ul>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || record_page.get() == 0
                    on:click=move |_| record_page.update(|p| *p = p.saturating_sub(1))>"Previous records"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || !has_more.get()
                    on:click=move |_| record_page.update(|p| *p += 1)>"More records"</button>
            </details>
            <Show when=move || kind.with(Option::is_some)>
                <fieldset disabled=move || state.editor.busy.get() || conflicted()>
                    <legend>{move || match kind.get() {
                        Some(Record::Event) => "Event", Some(Record::Calendar) => "Calendar definition",
                        Some(Record::Category) => "Event category", Some(Record::Geography) => "Atlas validity",
                        None => "",
                    }}</legend>
                    <Show when=move || kind.get() == Some(Record::Event)>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| switch_mode()>
                            {move || if advanced.get() { "Show event fields" } else { "Edit full event record" }}
                        </button>
                        <div class="controls">
                            <label>"Link article by slug" <input class:lf-control=true data-surface="well" prop:value=move || slug.get() on:input=move |ev| slug.set(event_target_value(&ev))/></label>
                            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || slug.with(|s| s.trim().is_empty()) on:click=move |_| link_article()>"Link wiki article"</button>
                        </div>
                    </Show>
                    <Show when=move || advanced.get()>
                        <label>"Record JSON"
                            <textarea class:lf-control=true data-surface="paper" class="chronology-json" spellcheck="false" prop:value=move || data.get()
                                on:input=move |ev| data.set(event_target_value(&ev))/>
                        </label>
                    </Show>
                    <Show when=move || !advanced.get() && kind.get() == Some(Record::Event)>
                        <div class="chronology-fields">
                            <Text label="Title" value=quick.title/>
                            <Text label="Axis" value=quick.axis/>
                            <Text label="Track" value=quick.track/>
                            <Text label="Color (#RRGGBB)" value=quick.color/>
                            <label>"Category"
                                <select class:lf-control=true data-surface="well" on:change=move |ev| quick.category.set(event_target_value(&ev))>
                                    <option value="" prop:selected=move || quick.category.with(String::is_empty)>"None"</option>
                                    {move || state.open.with(|o| o.as_ref().map(|o| o.document.categories.iter().map(|c| {
                                        view! { <option value=c.id.clone() prop:selected=quick.category.with(|id| id == &c.id)>{c.name.clone()}</option> }
                                    }).collect_view()))}
                                </select>
                            </label>
                            <label>"Canon"
                                <select class:lf-control=true data-surface="well" on:change=move |ev| quick.canon.set(event_target_value(&ev))>
                                    {["Canonical", "Disputed", "Hypothetical", "Non-canonical"].into_iter().map(|choice| view! {
                                        <option prop:selected=move || quick.canon.with(|c| c == choice)>{choice}</option>
                                    }).collect_view()}
                                </select>
                            </label>
                            <Text label="Date or start" value=quick.start/>
                            <label><input class:lf-native-choice=true type="checkbox" prop:checked=move || quick.span.get()
                                on:change=move |ev| quick.span.set(event_target_checked(&ev))/>"Spans time"</label>
                            <Show when=move || quick.span.get()><Text label="End" value=quick.end/></Show>
                        </div>
                        <p>"Use axis@tick or calendar/rule/[era/]year/day/tick-of-day. Empty dates are unknown. Use two dates separated by .. for a range, then ~ and a label for an approximation."</p>
                        <label>"Description" <textarea class:lf-control=true data-surface="paper" prop:value=move || quick.body.get()
                            on:input=move |ev| quick.body.set(event_target_value(&ev))/></label>
                    </Show>
                    <div class="controls">
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" on:click=move |_| save()>"Apply record"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| close()>"Cancel record edits"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || identity.with(String::is_empty) on:click=move |_| removing.update(|r| *r = !*r)>"Remove record…"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" hidden=move || !removing.get() on:click=move |_| {
                            if let Some(record) = kind.get_untracked() {
                                state.edit(ChronologyEdit::Remove { collection: record.collection(), id: identity.get_untracked() }, close);
                            }
                        }>"Confirm removal"</button>
                    </div>
                </fieldset>
            </Show>
        </details>
        </section>
    }
}

fn enforce_id(expected: &str, actual: &str) -> Result<(), String> {
    if expected.is_empty() || expected == actual {
        Ok(())
    } else {
        Err("Existing record IDs are stable. Create a new record to use a different ID.".into())
    }
}

#[component]
fn Text(label: &'static str, value: RwSignal<String>) -> impl IntoView {
    view! { <label>{label} <input class:lf-control=true data-surface="well" prop:value=move || value.get() on:input=move |ev| value.set(event_target_value(&ev))/></label> }
}

#[component]
pub(super) fn Calculator(state: ChronologyState) -> impl IntoView {
    let calendar_open = expect_context::<crate::panels::Panels>().sections.calendar;
    let first = RwSignal::new(String::new());
    let second = RwSignal::new(String::new());
    let calendar = RwSignal::new(String::new());
    let era = RwSignal::new(String::new());
    let offset = RwSignal::new(String::new());
    let output = RwSignal::new(String::new());
    let moment = RwSignal::new(None::<Moment>);
    Effect::new(move |_| {
        state.open.track();
        first.track();
        second.track();
        calendar.track();
        era.track();
        offset.track();
        output.set(String::new());
        moment.set(None);
    });
    let calculate = move || -> Result<(String, Moment), String> {
        let open = state
            .open
            .get_untracked()
            .ok_or("Open a chronology first.")?;
        let engine = ChronologyEngine::new(&open.document)?;
        let mut when = engine.resolve(&date_reference(&first.get_untracked())?)?;
        let offset = offset.get_untracked();
        if !offset.trim().is_empty() {
            when = when.add_ticks(
                offset
                    .trim()
                    .parse()
                    .map_err(|_| "Use a signed tick duration.")?,
            )?;
        }
        let mut result = format!("{}@{}", when.axis, when.tick);
        let second = second.get_untracked();
        let calendar = calendar.get_untracked();
        let era = era.get_untracked();
        let label = (!era.trim().is_empty()).then_some(era.trim());
        if label.is_some() && calendar.trim().is_empty() {
            return Err("Choose a target calendar for this era.".into());
        }
        if !calendar.trim().is_empty() {
            let engine = engine.calendar(calendar.trim())?;
            let date = engine.civil_at(&when, label)?;
            let parts = engine.date_parts(&date)?;
            result.push_str(&format!(
                " · {} year {}, day {} · {} day {}",
                date.rule, date.year, date.day, parts.segment, parts.day_in_segment
            ));
            if let Some(weekday) = parts.weekday {
                result.push_str(&format!(" · {weekday}"));
            }
            result.push_str(&format!(" · tick {} within day", date.time));
            if !parts.clock.is_empty() {
                result.push_str(&format!(
                    " · clock {:?}, {} remaining ticks",
                    parts.clock, parts.remaining_ticks
                ));
            }
        }
        if !second.trim().is_empty() {
            let end = engine.resolve(&date_reference(&second)?)?;
            result.push_str(&format!(" · {} elapsed ticks", end.elapsed_since(&when)?));
            if !calendar.trim().is_empty() {
                match engine
                    .calendar(calendar.trim())?
                    .completed_years(&when, &end)
                {
                    Ok(age) => result.push_str(&format!(" · {age} completed years")),
                    Err(message) => result.push_str(&format!(" · {message}")),
                }
            }
        }
        Ok((result, when))
    };
    view! {
        <details class="lf-section" open=move || calendar_open.get()>
            <summary on:click=move |ev| crate::panels::toggle_section(calendar_open, &ev)>"Date conversion, elapsed time and age"</summary>
            <form on:submit=move |ev| {
                ev.prevent_default();
                match calculate() {
                    Ok((text, when)) => { output.set(text); moment.set(Some(when)); }
                    Err(error) => { output.set(error); moment.set(None); }
                }
            }>
                <div class="chronology-fields">
                    <Text label="Date" value=first/>
                    <Text label="Second date (optional)" value=second/>
                    <Text label="Add signed ticks (optional)" value=offset/>
                    <Text label="Convert to calendar ID (optional)" value=calendar/>
                    <Text label="Target era ID (optional)" value=era/>
                </div>
                <p>"Dates accept axis@tick or calendar/rule/[era/]year/day/tick-of-day."</p>
                <div class="controls">
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal">"Calculate"</button>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || moment.with(Option::is_none)
                        on:click=move |_| if let Some(when) = moment.get_untracked() { state.inspect(when); }>"Inspect result date"</button>
                </div>
                <output aria-live="polite">{move || output.get()}</output>
            </form>
        </details>
    }
}
