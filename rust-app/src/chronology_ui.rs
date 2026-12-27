use std::{
    collections::{BTreeMap, BTreeSet},
    sync::Arc,
};

use leptos::prelude::*;
use loreforge_core::chronology::{
    AtlasTarget, ChronologyAction, ChronologyEdit, ChronologyEngine, Diagnostic, Event,
    HistoricalState, Moment, OpenChronology, Tick,
};
use serde::Serialize;
use wasm_bindgen_futures::spawn_local;

use crate::{atlas_ui::AtlasState, ui::Editor};

mod almanac;
mod editor;
mod timeline;

use editor::{Calculator, RecordEditor};
use timeline::{Timeline, Window};

#[derive(Clone, Copy)]
pub(crate) struct ChronologyState {
    pub editor: Editor,
    pub open: RwSignal<Option<Arc<OpenChronology>>>,
    pub date: RwSignal<Option<Moment>>,
    pub axis: RwSignal<String>,
    pub prefill: RwSignal<Option<HistoricalState>>,
    selected: RwSignal<String>,
    window: RwSignal<Window>,
}

impl ChronologyState {
    pub(crate) fn new(editor: Editor) -> Self {
        let state = Self {
            editor,
            open: RwSignal::new(None),
            date: RwSignal::new(None),
            axis: RwSignal::new("world".into()),
            prefill: RwSignal::new(None),
            selected: RwSignal::new(String::new()),
            window: RwSignal::new(Window::default()),
        };
        let seen = RwSignal::new(None);
        Effect::new(move |_| {
            let revision = editor.atlas_epoch.get();
            let generation = editor.workspace.with(|w| w.generation);
            if !editor.busy.get()
                && generation != 0
                && seen.get_untracked() != Some((revision, generation))
            {
                let changed_workspace = seen
                    .get_untracked()
                    .is_none_or(|(_, previous)| previous != generation);
                seen.set(Some((revision, generation)));
                state.open.set(None);
                state.prefill.set(None);
                if changed_workspace {
                    state.date.set(None);
                    state.selected.set(String::new());
                    state.axis.set("world".into());
                    state.window.set(Window::default());
                }
                spawn_local(async move {
                    let result: Result<OpenChronology, String> =
                        editor.empty("chronology_open").await;
                    if seen.get_untracked() != Some((revision, generation))
                        || editor.atlas_epoch.get_untracked() != revision
                        || state.open.with_untracked(Option::is_some)
                    {
                        return;
                    }
                    match result {
                        Ok(open) => state.install(open),
                        Err(error) => {
                            state.date.set(None);
                            editor.message.set(error);
                        }
                    }
                });
            }
        });
        state
    }

    pub(crate) fn enter(self, event: Option<String>) {
        if self.editor.locked() {
            return;
        }
        self.editor.auxiliary.set("");
        self.editor.calendar_mode.set(false);
        self.editor.atlas_active.set(false);
        self.editor.chronology_active.set(true);
        if self.open.with_untracked(Option::is_some) {
            if let Some(id) = event {
                self.select(id, true);
            }
        } else {
            self.reload(event);
        }
    }

    fn reload(self, focus: Option<String>) {
        self.editor.run(async move {
            let open = self.editor.empty("chronology_open").await?;
            self.install(open);
            if let Some(id) = focus {
                self.select(id, true);
            }
            Ok(String::new())
        });
    }

    fn install(self, open: OpenChronology) {
        let axes = axes(&open);
        if !axes.contains(&self.axis.get_untracked()) {
            if let Some(axis) = axes.first() {
                self.axis.set(axis.clone());
            }
        }
        self.open.set(Some(Arc::new(open)));
    }

    fn inspect(self, date: Moment) {
        self.axis.set(date.axis.clone());
        self.window.update(|window| window.center(date.tick));
        self.date.set(Some(date));
    }

    fn select(self, id: String, focus: bool) {
        if focus {
            self.open.with_untracked(|open| {
                let Some(open) = open else {
                    return;
                };
                let Some(event) = open.document.events.iter().find(|e| e.id == id) else {
                    return;
                };
                self.axis.set(event.axis.clone());
                if let Ok(engine) = ChronologyEngine::new(&open.document) {
                    if let Ok(timing) = engine.timing(event) {
                        if let Some(bound) = timing
                            .start
                            .map(|b| b.earliest)
                            .or_else(|| timing.end.map(|b| b.latest))
                        {
                            self.window.update(|w| w.center(bound));
                        }
                    }
                }
            });
        }
        self.selected.set(id);
    }

    fn edit(self, edit: ChronologyEdit, complete: impl FnOnce() + 'static) {
        let Some(open) = self.open.get_untracked() else {
            return;
        };
        #[derive(Serialize)]
        struct Request<'a> {
            expected: &'a str,
            edit: ChronologyEdit,
        }
        self.editor.run(async move {
            let next: OpenChronology = self
                .editor
                .call(
                    "chronology_edit",
                    Request {
                        expected: &open.token,
                        edit,
                    },
                )
                .await?;
            self.install(next);
            complete();
            Ok(
                "Chronology edit recovered locally. Save chronology to write it to the workspace."
                    .into(),
            )
        });
    }

    fn action(self, action: ChronologyAction) {
        let Some(open) = self.open.get_untracked() else {
            return;
        };
        #[derive(Serialize)]
        struct Request<'a> {
            expected: &'a str,
            action: ChronologyAction,
        }
        self.editor.run(async move {
            let next: OpenChronology = self
                .editor
                .call(
                    "chronology_action",
                    Request {
                        expected: &open.token,
                        action,
                    },
                )
                .await?;
            if !next.dirty {
                self.editor
                    .metadata
                    .update(|index| index.calendars.clone_from(&next.document.calendars));
            }
            self.install(next);
            Ok(match action {
                ChronologyAction::Save => "Saved chronology.",
                ChronologyAction::Undo => "Undid the chronology edit.",
                ChronologyAction::Redo => "Redid the chronology edit.",
                ChronologyAction::Discard => "Discarded the chronology draft.",
            }
            .into())
        });
    }

    pub(crate) fn open_article(self, id: String) {
        if self.editor.locked() {
            return;
        }
        self.editor.run(async move {
            self.editor.open_stable(&id).await?;
            Ok(String::new())
        });
    }

    pub(crate) fn target_events(self, target: &AtlasTarget) -> Vec<(String, String)> {
        self.open.with(|open| {
            open.as_ref()
                .map(|open| {
                    open.document
                        .events
                        .iter()
                        .filter(|e| e.atlas.contains(target))
                        .take(40)
                        .map(|e| (e.id.clone(), e.title.clone()))
                        .collect()
                })
                .unwrap_or_default()
        })
    }
}

fn axes(open: &OpenChronology) -> BTreeSet<String> {
    open.document
        .calendars
        .iter()
        .map(|c| c.axis.clone())
        .chain(open.document.events.iter().map(|e| e.axis.clone()))
        .chain(open.document.geography.iter().map(|h| h.axis.clone()))
        .collect()
}

#[component]
pub(crate) fn DateSelector(state: ChronologyState) -> impl IntoView {
    let input_axis = RwSignal::new("world".to_string());
    let ticks = RwSignal::new(String::new());
    Effect::new(move |_| {
        if let Some(date) = state.date.get() {
            input_axis.set(date.axis);
            ticks.set(date.tick.to_string());
        } else {
            input_axis.set(state.axis.get());
            ticks.set(String::new());
        }
    });
    view! {
        <form class="controls chronology-date" on:submit=move |ev| {
            ev.prevent_default();
            if state.open.with_untracked(Option::is_none) {
                state.editor.message.set("Load the chronology before inspecting a date.".into());
                return;
            }
            let axis = input_axis.get_untracked().trim().to_owned();
            match ticks.get_untracked().trim().parse::<Tick>() {
                Ok(tick) if loreforge_core::valid_id(&axis) => state.inspect(Moment { axis, tick }),
                _ => state.editor.message.set("Enter an axis ID and a signed decimal tick.".into()),
            }
        }>
            <label>"Historical axis" <input required maxlength="100" prop:value=move || input_axis.get()
                on:input=move |ev| input_axis.set(event_target_value(&ev))/></label>
            <label>"Historical tick" <input required maxlength="32" prop:value=move || ticks.get()
                on:input=move |ev| ticks.set(event_target_value(&ev))/></label>
            <button disabled=move || state.editor.busy.get() || state.editor.sketch_at_risk.get()>"Inspect date"</button>
            <button type="button" disabled=move || state.date.with(Option::is_none)
                on:click=move |_| state.date.set(None)>"Clear date"</button>
        </form>
    }
}

#[component]
pub(crate) fn ChronologyPanel(state: ChronologyState, atlas: AtlasState) -> impl IntoView {
    let show_recovery = RwSignal::new(false);
    let discard = RwSignal::new(false);
    let diagnostic_page = RwSignal::new(0_usize);
    Effect::new(move |_| {
        state.open.track();
        discard.set(false);
        show_recovery.set(false);
        diagnostic_page.set(0);
    });
    let diagnostics = Memo::new(move |_| {
        state.open.with(|open| {
            open.as_ref()
                .and_then(|open| {
                    ChronologyEngine::new(&open.document)
                        .ok()
                        .map(|e| e.diagnostics())
                })
                .unwrap_or_default()
        })
    });
    let events_by_id = Memo::new(move |_| {
        state.open.with(|open| {
            open.as_ref()
                .map(|open| {
                    open.document
                        .events
                        .iter()
                        .enumerate()
                        .map(|(index, event)| (event.id.clone(), index))
                        .collect::<BTreeMap<_, _>>()
                })
                .unwrap_or_default()
        })
    });
    let calendar_selection = RwSignal::new(String::new());
    let calendar_cursor = RwSignal::new(None::<Moment>);
    let generation = Memo::new(move |_| state.editor.workspace.with(|w| w.generation));
    Effect::new(move |_| {
        generation.track();
        calendar_selection.set(String::new());
        calendar_cursor.set(None);
    });
    let selected_date = Signal::derive(move || {
        state.open.with(|open| {
            let date = state.date.get()?;
            let open = open.as_ref()?;
            let id = calendar_selection.get();
            let c = open
                .document
                .calendars
                .iter()
                .find(|c| c.id == id && c.axis == date.axis)
                .or_else(|| open.document.calendars.iter().find(|c| c.axis == date.axis))?;
            let engine = loreforge_core::chronology::CalendarEngine::new(c).ok()?;
            let civil = engine.civil_at(&date, None).ok()?;
            let parts = engine.date_parts(&civil).ok()?;
            Some((
                parts.segment,
                parts.day_in_segment,
                civil.year,
                c.name.clone(),
            ))
        })
    });
    let selected_event = Signal::derive(move || {
        let selected = state.selected.get();
        events_by_id
            .with(|ids| ids.get(&selected).copied())
            .and_then(|index| {
                state.open.with(|open| {
                    open.as_ref()
                        .and_then(|open| open.document.events.get(index).cloned())
                })
            })
    });
    view! {
        <section class="module-host chronology" aria-label="Chronology" hidden=move || !state.editor.chronology_active.get()>
            <crate::presentation::Frame left_title="Chronology" right_title="Event inspector"
                left_heading=Some(Signal::derive(move||if state.editor.calendar_mode.get(){"Calendars"}else{"Chronology"}))
                right_heading=Some(Signal::derive(move||if state.editor.calendar_mode.get(){"Day inspector"}else{"Event inspector"}))
                left=Box::new(move||view!{
                    <div class="section stack"><span class="eyebrow">"Temporal tools"</span><DateSelector state/><Calculator state/></div>
                }.into_any())
                right=Box::new(move||view!{
                    <Show when=move||state.editor.calendar_mode.get()>
                        <div class="section stack"><span class="eyebrow">"Selected date"</span>
                            {move||selected_date.get().map(|(segment,day,year,calendar)|view!{
                                <div class="calendar-date"><span>{segment}</span><strong>{day}</strong><span>{year}</span></div>
                                <div class="property-line"><span>"Calendar"</span><b>{calendar}</b></div>
                            })}
                            <p class="hint">"Historical date selection follows the active calendar axis. Use the date calculator to convert among calendars."</p>
                        </div>
                    </Show>
                    <div class="section stack"><Show when=move||state.open.with(Option::is_some)>
                        <SelectedEvent state atlas event=selected_event/><RecordEditor state selected=selected_event/>
                    </Show></div>                <details class="validation-drawer">
                    <summary>{move || format!("Temporal validation ({})", diagnostics.with(Vec::len))}</summary>
                    <ul>{move || diagnostics.with(|issues| issues.iter().skip(diagnostic_page.get() * 100).take(100).map(|issue| {
                        let Diagnostic { event, related, severity, message } = issue;
                        let id = event.clone();
                        let severity = match severity {
                            loreforge_core::chronology::Severity::Contradiction => "Contradiction",
                            loreforge_core::chronology::Severity::Uncertain => "Uncertain",
                            loreforge_core::chronology::Severity::Incomplete => "Incomplete",
                            loreforge_core::chronology::Severity::Exception => "Exception",
                        };
                        view! {
                            <li>
                                <button disabled=id.is_empty() on:click=move |_| state.select(id.clone(), true)>{event.clone()}</button>
                                {format!(" {severity} · {} {message}", related.as_deref().unwrap_or_default())}
                            </li>
                        }
                    }).collect_view())}</ul>
                    <div class="controls" hidden=move || diagnostics.with(Vec::len) <= 100>
                        <button disabled=move || diagnostic_page.get() == 0
                            on:click=move |_| diagnostic_page.update(|p| *p = p.saturating_sub(1))>"Previous issues"</button>
                        <button disabled=move || (diagnostic_page.get() + 1) * 100 >= diagnostics.with(Vec::len)
                            on:click=move |_| diagnostic_page.update(|p| *p += 1)>"More issues"</button>
                    </div>
                </details>
                }.into_any())>
            <div class="module-toolbar"><span class="crumb">{move||if state.editor.calendar_mode.get(){"Calendars"}else{"Timeline"}}</span><div class="spacer"></div>
                <button disabled=move || state.editor.locked() on:click=move |_| state.reload(None)>"Reload chronology"</button>
                <button disabled=move || state.editor.locked() || !state.open.with(|o| o.as_ref().is_some_and(|d| d.can_undo && !d.conflict))
                    on:click=move |_| state.action(ChronologyAction::Undo)>"Undo"</button>
                <button disabled=move || state.editor.locked() || !state.open.with(|o| o.as_ref().is_some_and(|d| d.can_redo && !d.conflict))
                    on:click=move |_| state.action(ChronologyAction::Redo)>"Redo"</button>
                <button disabled=move || state.editor.locked() || !state.open.with(|o| o.as_ref().is_some_and(|d| d.dirty && !d.conflict))
                    on:click=move |_| state.action(ChronologyAction::Save)>"Save chronology"</button>
                <Show when=move || state.open.with(|o| o.as_ref().is_some_and(|d| d.dirty))>
                    <span>"Recovery saved locally"</span>
                    <button disabled=move || state.editor.locked() on:click=move |_| discard.update(|open| *open = !*open)>"Discard draft…"</button>
                    <button hidden=move || !discard.get() disabled=move || state.editor.locked()
                        on:click=move |_| { discard.set(false); state.action(ChronologyAction::Discard); }>"Confirm discard"</button>
                </Show>
            </div>
            <Show when=move || state.open.with(|o| o.as_ref().is_some_and(|d| d.conflict))>
                <p role="alert">"The saved chronology changed on disk. Copy the recovery data before discarding this draft."</p>
                <button on:click=move |_| show_recovery.update(|open| *open = !*open)>"Show recovery JSON"</button>
                <Show when=move || show_recovery.get()>
                    <textarea aria-label="Recoverable chronology" readonly prop:value=move || state.open.with(|o| o.as_ref()
                        .and_then(|d| serde_json::to_string_pretty(&d.document).ok()).unwrap_or_default())/>
                </Show>
            </Show>
            <Show when=move || state.open.with(Option::is_some) fallback=move||view!{
                <div class="stage"><div class="state-view"><div class="state-card"><div class="state-icon"><crate::presentation::Icon name="timeline"/></div><h2>{move||if state.editor.busy.get(){"Loading chronology…"}else{"Chronology unavailable"}}</h2><p>{move||state.editor.message.get()}</p><button class="primary" disabled=move||state.editor.locked() on:click=move |_|state.reload(None)>"Retry"</button></div></div></div>
            }>
                <div class="stage timeline-stage" hidden=move || state.editor.calendar_mode.get()>
                    <div class="timeline-sheet paper"><div class="timeline-title"><div><div class="eyebrow">"Chronology"</div><h1>"Timeline"</h1></div>
                    <div class="year-dial metal"><span>{move||if state.date.with(Option::is_some){"DATE"}else{"AXIS"}}</span><b>{move||selected_date.get().map(|(_,_,year,_)|year.to_string()).unwrap_or_else(||state.axis.get())}</b></div></div>
                    <Timeline state/>
                    </div>
                </div>
                <Show when=move||state.editor.calendar_mode.get()><almanac::Almanac state calendar=calendar_selection cursor=calendar_cursor/></Show>

            </Show>
            </crate::presentation::Frame>
        </section>
    }
}

#[component]
fn SelectedEvent(
    state: ChronologyState,
    atlas: AtlasState,
    event: Signal<Option<Event>>,
) -> impl IntoView {
    view! {
        {move || event.get().map(|event| {
            let date = state.open.with(|open| open.as_ref().and_then(|open| {
                let engine = ChronologyEngine::new(&open.document).ok()?;
                let timing = engine.timing(&event).ok()?;
                if !timing.instant || timing.uncertain { return None; }
                Some(Moment { axis: event.axis.clone(), tick: timing.start?.earliest })
            }));
            let evidence = match &event.occurrence {
                loreforge_core::chronology::Occurrence::Instant { at } => editor::describe_date(at),
                loreforge_core::chronology::Occurrence::Span { start, end } => {
                    format!("Start {} · End {}", editor::describe_date(start), editor::describe_date(end))
                }
            };
            let sources = event.sources.join("\n");
            view! {
                <article class="chronology-selection">
                    <h2>{event.title}</h2>
                    <p>{format!("{} · {}", event.canon.label(), event.id)}</p>
                    <p class="chronology-text">{evidence}</p>
                    <p class="chronology-text">{event.description}</p>
                    <p class="chronology-text">{event.notes}</p>
                    <p class="chronology-text">{sources}</p>
                    <div class="controls">
                        {date.map(|date| view! {
                            <button on:click=move |_| state.inspect(date.clone())>"Inspect event date"</button>
                        })}
                        {event.articles.into_iter().map(|id| {
                            let title = format!("Open article {}", &id[..8.min(id.len())]);
                            view! {
                                <button disabled=move || state.editor.locked() on:click=move |_| state.open_article(id.clone())>{title}</button>
                            }
                        }).collect_view()}
                        {event.atlas.into_iter().map(|target| {
                            let label = format!("Open atlas · {}", target.era_id());
                            view! {
                                <button disabled=move || state.editor.locked() on:click=move |_| atlas.open_history_target(target.clone())>{label}</button>
                            }
                        }).collect_view()}
                    </div>
                </article>
            }
        })}
    }
}

#[component]
pub(crate) fn ArticleEvents(
    state: ChronologyState,
    stable: Signal<Option<String>>,
) -> impl IntoView {
    view! {
        {move || stable.get().and_then(|id| state.open.with(|open| open.as_ref().map(|open| {
            open.document.events.iter().filter(|e| e.articles.contains(&id))
                .take(40).map(|e| (e.id.clone(), e.title.clone())).collect::<Vec<_>>()
        }))).filter(|events| !events.is_empty()).map(|events| view! {
            <h2>"Timeline events"</h2>
            <div class="controls">
                {events.into_iter().map(|(id, title)| view! {
                    <button disabled=move || state.editor.locked() on:click=move |_| state.enter(Some(id.clone()))>{title}</button>
                }).collect_view()}
            </div>
        })}
    }
}
