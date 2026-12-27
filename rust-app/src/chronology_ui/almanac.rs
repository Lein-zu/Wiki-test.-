//! A bounded calendar view driven by the existing exact calendar engine.
use super::*;
use loreforge_core::chronology::CalendarEngine;

#[derive(Clone, PartialEq)]
struct Day {
    label: String,
    weekday: Option<String>,
    moment: Moment,
    events: Vec<(String, String)>,
}
#[derive(Clone, PartialEq)]
struct AlmanacPage {
    name: String,
    segment: String,
    year: i64,
    weekdays: Vec<String>,
    days: Vec<Day>,
    before: Option<Moment>,
    after: Option<Moment>,
}
fn page(
    open: &OpenChronology,
    id: &str,
    cursor: Option<Moment>,
    event_index: Option<&(
        loreforge_core::chronology::TimelineIndex,
        BTreeMap<String, String>,
    )>,
) -> Result<AlmanacPage, String> {
    let calendar = open
        .document
        .calendars
        .iter()
        .find(|c| c.id == id)
        .or_else(|| open.document.calendars.first())
        .ok_or("Create a calendar in the inspector.")?;
    let engine = CalendarEngine::new(calendar)?;
    let first = calendar.rules.first().ok_or("Calendar has no rule.")?;
    let at = cursor
        .filter(|m| m.axis == calendar.axis)
        .unwrap_or_else(|| Moment {
            axis: calendar.axis.clone(),
            tick: first.anchor,
        });
    let civil = engine.civil_at(&at, None)?;
    let parts = engine.date_parts(&civil)?;
    let rule = calendar
        .rules
        .iter()
        .find(|r| r.id == civil.rule)
        .ok_or("Missing reform rule.")?;
    // Start with the containing 42-day page. Use validated civil dates for every cell,
    // including calendar reforms, intercalary segments and years without year zero.
    let start = (parts.day_in_segment.saturating_sub(1) / 42) * 42 + 1;
    let events = |moment: &Moment| {
        let Some((index, titles)) = event_index else {
            return Vec::new();
        };
        let end = moment
            .add_ticks(i128::from(rule.ticks_per_day.saturating_sub(1)))
            .map(|m| m.tick)
            .unwrap_or(moment.tick);
        index
            .query(moment.tick, end, 0, 3, |_| true)
            .into_iter()
            .filter_map(|row| {
                titles
                    .get(&row.id)
                    .map(|title| (row.id.clone(), title.clone()))
            })
            .collect::<Vec<_>>()
    };
    let mut days = Vec::new();
    let mut before = None;
    let mut after = None;
    let make_date =
        |day| engine.date_in_segment(&civil.rule, None, civil.year, &parts.segment, day, 0);
    for day in start..start.saturating_add(42) {
        if let Ok(d) = make_date(day) {
            let moment = engine.to_moment(&d)?;
            if days.is_empty() {
                before = moment
                    .subtract_ticks(1)
                    .ok()
                    .filter(|m| engine.civil_at(m, None).is_ok());
            }
            let weekday = engine.date_parts(&d)?.weekday;
            after = moment
                .add_ticks(i128::from(rule.ticks_per_day))
                .ok()
                .filter(|m| engine.civil_at(m, None).is_ok());
            let events = events(&moment);
            days.push(Day {
                label: day.to_string(),
                weekday,
                moment,
                events,
            });
        }
    }
    if days.is_empty() {
        // Reform boundary inside a day: still expose the exact current civil day.
        days.push(Day {
            label: parts.day_in_segment.to_string(),
            weekday: parts.weekday,
            moment: at.clone(),
            events: events(&at),
        });
        before = at.subtract_ticks(i128::from(rule.ticks_per_day)).ok();
        after = at.add_ticks(i128::from(rule.ticks_per_day)).ok();
    }
    Ok(AlmanacPage {
        name: calendar.name.clone(),
        segment: parts.segment,
        year: civil.year,
        weekdays: rule.weekdays.clone(),
        days,
        before,
        after,
    })
}
#[component]
pub(super) fn Almanac(
    state: ChronologyState,
    calendar: RwSignal<String>,
    cursor: RwSignal<Option<Moment>>,
) -> impl IntoView {
    let event_index = Memo::new(move |_| {
        state.open.with(|o| {
            let open = o.as_ref()?;
            let selected = calendar.get();
            let calendar = open
                .document
                .calendars
                .iter()
                .find(|c| c.id == selected)
                .or_else(|| open.document.calendars.first())?;
            let engine = ChronologyEngine::new(&open.document).ok()?;
            Some((
                engine.timeline(&calendar.axis),
                open.document
                    .events
                    .iter()
                    .map(|e| (e.id.clone(), e.title.clone()))
                    .collect::<BTreeMap<_, _>>(),
            ))
        })
    });
    let displayed = Memo::new(move |_| {
        state.open.with(|o| {
            o.as_ref()
                .ok_or("Open chronology.".to_owned())
                .and_then(|o| {
                    event_index.with(|index| page(o, &calendar.get(), cursor.get(), index.as_ref()))
                })
        })
    });
    view! {
        <div class="stage calendar-stage"><div class="almanac paper">
            <div class="almanac-head"><div><div class="eyebrow">{move||displayed.with(|p|p.as_ref().map(|p|format!("{} · Year {}",p.name,p.year)).unwrap_or_else(|_|"World calendar".into()))}</div>
                <h1>{move||displayed.with(|p|p.as_ref().map(|p|p.segment.clone()).unwrap_or_else(|_|"Calendars".into()))}</h1>
                <p>{move||displayed.with(|p|p.as_ref().map(|p|format!("{} days on this page",p.days.len())).unwrap_or_default())}</p>
            </div>
            <div class="controls month-nav">
                <label class="field"><span class="visually-hidden">"Calendar"</span><select aria-label="Calendar" on:change=move|e|{calendar.set(event_target_value(&e));cursor.set(None);}>
                    {move||state.open.with(|o|o.as_ref().map(|o|o.document.calendars.iter().map(|c|view!{<option value=c.id.clone() prop:selected=c.id==calendar.get()>{c.name.clone()}</option>}).collect_view()))}
                </select></label>
                <button disabled=move||displayed.with(|p|p.as_ref().map_or(true,|p|p.before.is_none())) on:click=move |_|cursor.set(displayed.with_untracked(|p|p.as_ref().ok().and_then(|p|p.before.clone())))>"Previous"</button>
                <button disabled=move||displayed.with(|p|p.as_ref().map_or(true,|p|p.after.is_none())) on:click=move |_|cursor.set(displayed.with_untracked(|p|p.as_ref().ok().and_then(|p|p.after.clone())))>"Next"</button>
            </div>
            <div class="almanac-seal"><crate::presentation::Icon name="star"/></div></div>
            {move||match displayed.get(){
                Err(error)=>view!{<div class="state-view"><div class="state-card"><h2>{error}</h2></div></div>}.into_any(),
                Ok(p)=>{
                    let named_week=!p.weekdays.is_empty() && p.weekdays.len()<=14 && p.days.iter().all(|d|d.weekday.is_some());
                    let columns=if named_week{p.weekdays.len()}else{7};
                    let blank=if named_week {p.days.first().and_then(|d|d.weekday.as_ref()).and_then(|name|p.weekdays.iter().position(|n|n==name)).unwrap_or(0)}else{0};
                    let header=p.weekdays;
                    // Irregular weeks retain explicit day names in every cell, without
                    // forcing a seven-day calendar or interpreting tick values in JS.
                    view!{
                        {named_week.then(||view!{<div class="calendar-week" style=format!("grid-template-columns:repeat({columns},minmax(0,1fr))")>{header.into_iter().map(|d|view!{<span>{d}</span>}).collect_view()}</div>})}
                        <div class="calendar-grid" style=format!("grid-template-columns:repeat({columns},minmax(0,1fr))")>
                            {(0..blank).map(|_|view!{<div class="day blank" aria-hidden="true"></div>}).collect_view()}
                            {p.days.into_iter().map(|day|{
                                let selected=day.moment.clone();
                                let pressed=selected.clone();
                                let moment=day.moment;
                                view!{<button class="day" aria-pressed=move||state.date.with(|v|(v.as_ref()==Some(&pressed)).to_string()) class:chosen=move||state.date.with(|v|v.as_ref()==Some(&selected))
                                    disabled=move||state.editor.sketch_at_risk.get()
                                    on:click=move |_|state.inspect(moment.clone())><strong>{day.label}</strong>{(!named_week).then(||view!{<small>{day.weekday}</small>})}{day.events.into_iter().map(|(_,title)|view!{<span class="cal-event">{title}</span>}).collect_view()}</button>}
                            }).collect_view()}
                        </div>
                        <div class="almanac-foot"><span><i class="dot"></i>" Historical event"</span><div class="spacer"></div>{move||state.date.with(|d|d.as_ref().map(|d|format!("Selected: {}@{}",d.axis,d.tick)).unwrap_or_else(||"Choose a day to inspect the historical date.".into()))}</div>
                    }.into_any()
                }
            }}
        </div></div>
    }
}
