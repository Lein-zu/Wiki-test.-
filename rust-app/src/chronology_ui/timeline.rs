use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use leptos::{html, prelude::*};
use loreforge_core::chronology::{
    Bounds, ChronologyEngine, Moment, Tick, TimelineIndex, Timing, TICK_LIMIT,
};

use super::{axes, ChronologyState};

const PAGE: usize = 80;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) struct Window {
    start: Tick,
    end: Tick,
}

impl Default for Window {
    fn default() -> Self {
        Self::new(-500, 500)
    }
}

impl Window {
    fn new(start: i128, end: i128) -> Self {
        let start = start.clamp(-TICK_LIMIT, TICK_LIMIT - 1);
        let end = end.clamp(start + 1, TICK_LIMIT);
        Self {
            start: Tick::new(start).unwrap(),
            end: Tick::new(end).unwrap(),
        }
    }

    fn width(self) -> i128 {
        self.end.get() - self.start.get()
    }

    fn shift(&mut self, delta: i128) {
        let delta = delta.clamp(-TICK_LIMIT - self.start.get(), TICK_LIMIT - self.end.get());
        *self = Self::new(self.start.get() + delta, self.end.get() + delta);
    }

    pub fn center(&mut self, tick: Tick) {
        let center = self.start.get() + self.width() / 2;
        self.shift(tick.get() - center);
    }

    fn zoom(&mut self, zoom_in: bool, cursor: i128) {
        let width = self.width();
        let next = if zoom_in {
            width * 4 / 5
        } else {
            width * 5 / 4 + 1
        }
        .clamp(1, TICK_LIMIT * 2);
        let start = (self.start.get() + (width - next) * cursor / 10_000)
            .clamp(-TICK_LIMIT, TICK_LIMIT - next);
        *self = Self::new(start, start + next);
    }

    fn percent(self, tick: i128) -> f64 {
        let scaled = (tick.clamp(self.start.get(), self.end.get()) - self.start.get()) * 10_000
            / self.width();
        scaled as f64 / 100.0
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
struct Row {
    id: String,
    title: String,
    track: String,
    status: String,
    category: String,
    color: String,
    timing: Option<Timing>,
    extent: Option<(i128, i128)>,
}

#[derive(PartialEq, Eq)]
struct ViewIndex {
    index: TimelineIndex,
    rows: BTreeMap<String, Row>,
    search: BTreeMap<String, String>,
    tracks: BTreeSet<String>,
}

fn describe(bounds: Option<Bounds>) -> String {
    match bounds {
        Some(bounds) if bounds.earliest == bounds.latest => bounds.earliest.to_string(),
        Some(bounds) => format!("{} to {}", bounds.earliest, bounds.latest),
        None => "Unknown".into(),
    }
}

#[component]
pub(super) fn Timeline(state: ChronologyState) -> impl IntoView {
    let timeline_tracks_open = expect_context::<crate::panels::Panels>()
        .sections
        .timeline_tracks;
    let search = RwSignal::new(String::new());
    let status = RwSignal::new(String::new());
    let category = RwSignal::new(String::new());
    let mode = RwSignal::new("chart".to_owned());
    let collapsed = RwSignal::new(BTreeSet::<String>::new());
    let page = RwSignal::new(0_usize);
    let index = Memo::new(move |_| {
        let axis = state.axis.get();
        state.open.with(|open| {
            let open = open.as_ref()?;
            let doc = &open.document;
            let engine = ChronologyEngine::new(doc).ok()?;
            let categories: BTreeMap<_, _> =
                doc.categories.iter().map(|c| (c.id.as_str(), c)).collect();
            let mut rows = BTreeMap::new();
            let mut searchable = BTreeMap::new();
            let mut tracks = BTreeSet::new();
            for event in doc.events.iter().filter(|e| e.axis == axis) {
                let track = if event.track.trim().is_empty() {
                    "General".to_string()
                } else {
                    event.track.clone()
                };
                let group = event.category.as_deref().and_then(|c| categories.get(c));
                tracks.insert(track.clone());
                searchable.insert(
                    event.id.clone(),
                    format!(
                        "{} {} {} {} {} {} {} {}",
                        event.title,
                        event.id,
                        event.description,
                        event.notes,
                        track,
                        event.participants.join(" "),
                        event.locations.join(" "),
                        event.sources.join(" ")
                    )
                    .to_lowercase(),
                );
                rows.insert(
                    event.id.clone(),
                    Row {
                        id: event.id.clone(),
                        title: event.title.clone(),
                        track,
                        status: event.canon.label().into(),
                        category: event.category.clone().unwrap_or_default(),
                        color: event
                            .color
                            .clone()
                            .or_else(|| group.map(|c| c.color.clone()))
                            .unwrap_or_else(|| "#81a6e1".into()),
                        timing: engine.timing(event).ok(),
                        extent: None,
                    },
                );
            }
            Some(Arc::new(ViewIndex {
                index: engine.timeline(&axis),
                rows,
                search: searchable,
                tracks,
            }))
        })
    });
    let visible = Memo::new(move |_| {
        if !state.editor.chronology_active.get() {
            return Vec::new();
        }
        let window = state.window.get();
        let search = search.with(|s| s.trim().to_lowercase());
        let status = status.get();
        let category = category.get();
        let collapsed = collapsed.get();
        let page = page.get();
        let mode = mode.get();
        index.with(|index| {
            let Some(index) = index else {
                return Vec::new();
            };
            let matches = |id: &str| {
                let row = &index.rows[id];
                (status.is_empty() || status == row.status)
                    && (category.is_empty() || category == row.category)
                    && !collapsed.contains(&row.track)
                    && (search.is_empty() || index.search[id].contains(&search))
            };
            if mode == "undated" {
                return index
                    .index
                    .undated()
                    .iter()
                    .filter(|id| matches(id))
                    .skip(page * PAGE)
                    .take(PAGE + 1)
                    .map(|id| index.rows[id].clone())
                    .collect();
            }
            let (start, end) = if mode == "table" || mode == "list" {
                (
                    Tick::new(-TICK_LIMIT).unwrap(),
                    Tick::new(TICK_LIMIT).unwrap(),
                )
            } else {
                (window.start, window.end)
            };
            index
                .index
                .query(start, end, page * PAGE, PAGE + 1, matches)
                .into_iter()
                .map(|item| {
                    let mut row = index.rows[&item.id].clone();
                    row.extent = Some((item.start, item.end));
                    row
                })
                .collect::<Vec<_>>()
        })
    });
    Effect::new(move |_| {
        search.track();
        status.track();
        category.track();
        collapsed.track();
        mode.track();
        state.window.track();
        state.axis.track();
        state.open.track();
        page.set(0);
    });
    let value_from = RwSignal::new(String::new());
    let value_to = RwSignal::new(String::new());
    Effect::new(move |_| {
        let window = state.window.get();
        value_from.set(window.start.to_string());
        value_to.set(window.end.to_string());
    });
    let frame = NodeRef::<html::Div>::new();
    let drag = RwSignal::new(None::<i32>);
    let nav = move |direction: i128| {
        state
            .window
            .update(|w| w.shift((w.width() / 3).max(1) * direction))
    };
    let zoom = move |inside| state.window.update(|w| w.zoom(inside, 5_000));
    let groups = move || {
        let window = state.window.get();
        let current = state.date.get().filter(|d| d.axis == state.axis.get());
        let mut groups = BTreeMap::<String, Vec<Row>>::new();
        // A queued render can run as the workspace switch disposes this panel.
        let _ = visible.try_with(|rows| {
            for row in rows.iter().take(PAGE) {
                groups
                    .entry(row.track.clone())
                    .or_default()
                    .push(row.clone());
            }
        });
        groups.into_iter().map(|(name, rows)| view! {
            <section class="timeline-track">
                <h3>{name}</h3>
                {rows.into_iter().filter_map(|row| {
                    let (start, end) = row.extent?;
                    let left = window.percent(start).min(99.6);
                    let width = (window.percent(end) - left).max(0.0);
                    let id = row.id;
                    let timing = row.timing?;
                    let exact = !timing.uncertain;
                    let marker = timing.instant && exact;
                    let guaranteed = (!timing.instant && !exact).then(|| {
                        let start = timing.start?.latest.get();
                        let end = timing.end?.earliest.get();
                        let left = window.percent(start);
                        let width = window.percent(end) - left;
                        (start <= end && width > 0.0).then(|| format!("left:{left}%;width:{width}%;--event-color:{};", row.color))
                    }).flatten();
                    let cursor = current.as_ref().filter(|d| window.start <= d.tick && d.tick <= window.end)
                        .map(|d| format!("left:{}%;", window.percent(d.tick.get())));
                    let title = format!("{} · {} · {}", row.title, describe(timing.start), describe(timing.end));
                    let style = format!("left:{left}%;width:{width}%;--event-color:{};", row.color);
                    let selected = id.clone();
                    let label = row.title.clone();
                    Some(view! {
                        <div class="timeline-lane">
                            {guaranteed.map(|style| view! { <div class="timeline-guaranteed" style=style aria-hidden="true"></div> })}
                            {cursor.map(|style| view! { <div class="timeline-cursor" style=style aria-hidden="true"></div> })}
                            <button class="timeline-event" class:uncertain=!exact class:instant=marker
                                class:selected=move || state.selected.with(|s| s == &selected)
                                style=style title=title aria-label=label
                                on:click=move |_| state.select(id.clone(), false)>
                                <span>{row.title}</span>
                            </button>
                        </div>
                    })
                }).collect_view()}
            </section>
        }).collect_view()
    };
    let ticks = move || {
        let window = state.window.get();
        let shown =
            (0..=4).map(|i| Tick::new(window.start.get() + window.width() * i / 4).unwrap());
        let axis = state.axis.get();
        state.open.with(|open| {
            let calendar = open
                .as_ref()
                .and_then(|open| open.document.calendars.iter().find(|c| c.axis == axis));
            let engine =
                calendar.and_then(|c| loreforge_core::chronology::CalendarEngine::new(c).ok());
            shown
                .map(|tick| {
                    let moment = Moment {
                        axis: axis.clone(),
                        tick,
                    };
                    let caption = engine
                        .as_ref()
                        .and_then(|e| e.civil_at(&moment, None).ok())
                        .map_or_else(
                            || tick.to_string(),
                            |d| format!("{} · day {}", d.year, d.day),
                        );
                    let exact = tick.to_string();
                    view! { <span title=exact>{caption}</span> }
                })
                .collect_view()
        })
    };
    view! {
        <div class="controls chronology-bar lf-aux-toolbar">
            <label>"Axis"
                <select class:lf-control=true data-surface="well" aria-label="Temporal axis" on:change=move |ev| { state.axis.set(event_target_value(&ev)); state.window.set(Window::default()); }>
                    {move || state.open.with(|open| {
                        let mut choices = open.as_ref().map(|open| axes(open)).unwrap_or_default();
                        choices.insert(state.axis.get());
                        choices.into_iter().map(|axis| {
                            let selected = state.axis.with(|s| s == &axis);
                            let label = axis.clone();
                            view! { <option prop:selected=selected value=axis>{label}</option> }
                        }).collect_view()
                    })}
                </select>
            </label>
            <label>"Search events" <input class:lf-control=true data-surface="well" prop:value=move || search.get() on:input=move |ev| search.set(event_target_value(&ev))/></label>
            <label>"Canon"
                <select class:lf-control=true data-surface="well" aria-label="Canon status" on:change=move |ev| status.set(event_target_value(&ev))>
                    <option value="">"All statuses"</option><option>"Canonical"</option><option>"Disputed"</option>
                    <option>"Hypothetical"</option><option>"Non-canonical"</option>
                </select>
            </label>
            <label>"Category"
                <select class:lf-control=true data-surface="well" aria-label="Timeline category" on:change=move |ev| category.set(event_target_value(&ev))>
                    <option value="">"All categories"</option>
                    {move || state.open.with(|open| open.as_ref().map(|open| open.document.categories.iter()
                        .map(|cat| view! { <option value=cat.id.clone()>{cat.name.clone()}</option> }).collect_view()))}
                </select>
            </label>
            <label>"View"
                <select class:lf-control=true data-surface="well" aria-label="Timeline view" on:change=move |ev| mode.set(event_target_value(&ev))>
                    <option value="chart">"Timeline"</option><option value="list">"Event list"</option>
                    <option value="table">"Chronological table"</option><option value="undated">"Unplaced events"</option>
                </select>
            </label>
            <details class="timeline-groups lf-section" open=move || timeline_tracks_open.get()>
                <summary on:click=move |ev| crate::panels::toggle_section(timeline_tracks_open, &ev)>"Tracks"</summary>
                {move || index.try_with(|index| index.as_ref().map(|index| index.tracks.iter().map(|track| {
                    let name = track.clone();
                    let check = track.clone();
                    view! {
                        <label><input class:lf-native-choice=true type="checkbox" prop:checked=move || !collapsed.with(|rows| rows.contains(&check))
                            on:change=move |ev| collapsed.update(|rows| {
                                if event_target_checked(&ev) { rows.remove(&name); } else { rows.insert(name.clone()); }
                            })/>{track.clone()}</label>
                    }
                }).collect_view())).flatten()}
            </details>
        </div>
        <Show when=move || mode.with(|s| s == "chart")>
            <div class="controls">
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Earlier" on:click=move |_| nav(-1)>"←"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Later" on:click=move |_| nav(1)>"→"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Zoom out" on:click=move |_| zoom(false)>"−"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-label="Zoom in" on:click=move |_| zoom(true)>"+"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| index.with_untracked(|i| {
                    if let Some((start, end)) = i.as_ref().and_then(|i| i.index.extent()) {
                        let padding = ((end - start) / 20).max(10);
                        state.window.set(Window::new(start - padding, end + padding));
                    }
                })>"Fit dated events"</button>
                <form class="controls" on:submit=move |ev| {
                    ev.prevent_default();
                    match (value_from.get_untracked().trim().parse::<Tick>(), value_to.get_untracked().trim().parse::<Tick>()) {
                        (Ok(from), Ok(to)) if from < to => state.window.set(Window { start: from, end: to }),
                        _ => state.editor.message.set("Enter increasing ticks for the visible range.".into()),
                    }
                }>
                    <label>"From tick" <input class:lf-control=true data-surface="well" prop:value=move || value_from.get() on:input=move |ev| value_from.set(event_target_value(&ev))/></label>
                    <label>"To tick" <input class:lf-control=true data-surface="well" prop:value=move || value_to.get() on:input=move |ev| value_to.set(event_target_value(&ev))/></label>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal">"Go to range"</button>
                </form>
            </div>
            <div class="timeline-chart" node_ref=frame tabindex="0" role="region" aria-label="Timeline. Drag, use arrow keys or use plus and minus."
                on:mousedown=move |ev: web_sys::MouseEvent| { if ev.button() == 0 { drag.set(Some(ev.client_x())); } }
                on:mouseup=move |_| drag.set(None)
                on:mouseleave=move |_| drag.set(None)
                on:mousemove=move |ev: web_sys::MouseEvent| {
                    let previous = drag.get_untracked();
                    if ev.buttons() != 1 { drag.set(None); return; }
                    if let (Some(previous), Some(node)) = (previous, frame.get_untracked()) {
                        let dx = i128::from(previous) - i128::from(ev.client_x());
                        let width = i128::from(node.client_width().max(1));
                        state.window.update(|w| {
                            let dx = dx.clamp(-width, width);
                            let delta = w.width() / width * dx + w.width() % width * dx / width;
                            w.shift(delta);
                        });
                        drag.set(Some(ev.client_x()));
                    }
                }
                on:wheel=move |ev: web_sys::WheelEvent| {
                    let Some(node) = frame.get_untracked() else { return; };
                    if ev.ctrl_key() || ev.alt_key() {
                        ev.prevent_default();
                        let offset = f64::from(ev.client_x()) - node.get_bounding_client_rect().left();
                        let cursor = ((offset / f64::from(node.client_width().max(1))).clamp(0.0, 1.0) * 10_000.0) as i128;
                        state.window.update(|w| w.zoom(ev.delta_y() < 0.0, cursor));
                    } else if ev.shift_key() || ev.delta_x() != 0.0 {
                        ev.prevent_default();
                        let delta = if ev.delta_x() != 0.0 { ev.delta_x() } else { ev.delta_y() };
                        state.window.update(|w| w.shift(w.width() * (delta.clamp(-200.0, 200.0) as i128) / 500));
                    }
                }
                on:keydown=move |ev: web_sys::KeyboardEvent| {
                if ev.ctrl_key() || ev.meta_key() || ev.alt_key() || ev.is_composing() || ev.default_prevented() { return; }
                    match ev.key().as_str() {
                        "ArrowLeft" => nav(-1), "ArrowRight" => nav(1), "+" | "=" => zoom(true), "-" => zoom(false),
                        _ => return,
                    }
                    ev.prevent_default();
                }>
                <div class="timeline-ruler">{ticks}</div>
                {groups}
            </div>
            <p>"Dashed bars show possible dates. A solid segment marks time covered under every allowed date. Use Ctrl + wheel to zoom and Shift + wheel to pan."</p>
        </Show>
        <Show when=move || mode.with(|s| s == "table")>
            <div class="chronology-table"><table>
                <thead><tr><th>"Event"</th><th>"Earliest to latest start"</th><th>"Earliest to latest end"</th><th>"Track"</th><th>"Canon"</th></tr></thead>
                <tbody>{move || visible.try_with(|rows| rows.iter().take(PAGE).map(|row| {
                    let id = row.id.clone();
                    let start = describe(row.timing.and_then(|t| t.start));
                    let end = if row.timing.is_some_and(|t| t.instant) { "Instant".into() } else { describe(row.timing.and_then(|t| t.end)) };
                    view! {
                        <tr>
                            <td><button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| state.select(id.clone(), false)>{row.title.clone()}</button></td>
                            <td>{start}</td><td>{end}</td><td>{row.track.clone()}</td><td>{row.status.clone()}</td>
                        </tr>
                    }
                }).collect_view())}</tbody>
            </table></div>
        </Show>
        <Show when=move || mode.with(|s| s == "list" || s == "undated")>
            <ul>{move || visible.try_with(|rows| rows.iter().take(PAGE).map(|row| {
                let id = row.id.clone();
                view! {
                    <li><button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| state.select(id.clone(), false)>{row.title.clone()}</button>
                    {format!(" · {} · {}", row.track, row.status)}</li>
                }
            }).collect_view())}</ul>
        </Show>
        <div class="controls">
            <p hidden=move || !visible.try_with(Vec::is_empty).unwrap_or(true)>"No matching events in this view."</p>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || page.get() == 0 on:click=move |_| page.update(|p| *p = p.saturating_sub(1))>"Previous events"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || visible.try_with(Vec::len).unwrap_or_default() <= PAGE on:click=move |_| page.update(|p| *p += 1)>"More events"</button>
        </div>
    }
}
