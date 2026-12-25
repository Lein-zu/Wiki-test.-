//! A bounded calendar view driven by the existing exact calendar engine.
use super::*;
use loreforge_core::chronology::{CalendarEngine};

#[derive(Clone, PartialEq)]
struct Day {
    label: String,
    weekday: Option<String>,
    moment: Moment,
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
fn page(open: &OpenChronology, id: &str, cursor: Option<Moment>) -> Result<AlmanacPage,String> {
    let calendar=open.document.calendars.iter().find(|c|c.id==id)
        .or_else(||open.document.calendars.first()).ok_or("Create a calendar in the inspector.")?;
    let engine=CalendarEngine::new(calendar)?;
    let first=calendar.rules.first().ok_or("Calendar has no rule.")?;
    let at=cursor.filter(|m|m.axis==calendar.axis).unwrap_or_else(||Moment{axis:calendar.axis.clone(),tick:first.anchor});
    let civil=engine.civil_at(&at,None)?;
    let parts=engine.date_parts(&civil)?;
    let rule=calendar.rules.iter().find(|r|r.id==civil.rule).ok_or("Missing reform rule.")?;
    // Start with the containing 42-day page. Use validated civil dates for every cell,
    // including calendar reforms, intercalary segments and years without year zero.
    let start=(parts.day_in_segment.saturating_sub(1)/42)*42+1;
    let mut days=Vec::new();
    let mut before=None;
    let mut after=None;
    let make_date=|day|engine.date_in_segment(&civil.rule,None,civil.year,&parts.segment,day,0);
    for day in start..start.saturating_add(42) {
        if let Ok(d)=make_date(day) {
            let moment=engine.to_moment(&d)?;
            if days.is_empty() {
                before=moment.subtract_ticks(1).ok().filter(|m|engine.civil_at(m,None).is_ok());
            }
            let weekday=engine.date_parts(&d)?.weekday;
            after=moment.add_ticks(i128::from(rule.ticks_per_day)).ok().filter(|m|engine.civil_at(m,None).is_ok());
            days.push(Day{label:day.to_string(),weekday,moment});
        }
    }
    if days.is_empty() {
        // Reform boundary inside a day: still expose the exact current civil day.
        days.push(Day{label:parts.day_in_segment.to_string(),weekday:parts.weekday,moment:at.clone()});
        before=at.subtract_ticks(i128::from(rule.ticks_per_day)).ok();
        after=at.add_ticks(i128::from(rule.ticks_per_day)).ok();
    }
    Ok(AlmanacPage{name:calendar.name.clone(),segment:parts.segment,year:civil.year,weekdays:rule.weekdays.clone(),days,before,after})
}
#[component]
pub(super) fn Almanac(state: ChronologyState) -> impl IntoView {
    let calendar=RwSignal::new(String::new());
    let cursor=RwSignal::new(None::<Moment>);
    let generation=Signal::derive(move||state.editor.workspace.with(|w|w.generation));
    Effect::new(move |_| {generation.get();calendar.set(String::new());cursor.set(None);});
    let displayed=Memo::new(move |_|state.open.with(|o|o.as_ref().ok_or("Open chronology.".to_owned()).and_then(|o|page(o,&calendar.get(),cursor.get()))));
    view!{
        <div class="stage calendar-stage"><div class="almanac paper">
            <div class="almanac-head"><div><div class="eyebrow">"World calendar"</div>
                <h1>{move||displayed.with(|p|p.as_ref().map(|p|p.name.clone()).unwrap_or_else(|_|"Calendars".into()))}</h1>
                <p>{move||displayed.with(|p|p.as_ref().map(|p|format!("{} · {}",p.segment,p.year)).unwrap_or_default())}</p>
            </div><div class="almanac-seal"><crate::presentation::Icon name="calendar"/></div></div>
            <div class="controls">
                <label class="field">"Calendar"<select aria-label="Calendar" on:change=move|e|{calendar.set(event_target_value(&e));cursor.set(None);}>
                    {move||state.open.with(|o|o.as_ref().map(|o|o.document.calendars.iter().map(|c|view!{<option value=c.id.clone()>{c.name.clone()}</option>}).collect_view()))}
                </select></label>
                <button disabled=move||displayed.with(|p|p.as_ref().map_or(true,|p|p.before.is_none())) on:click=move |_|cursor.set(displayed.with_untracked(|p|p.as_ref().ok().and_then(|p|p.before.clone())))>"Previous"</button>
                <button disabled=move||displayed.with(|p|p.as_ref().map_or(true,|p|p.after.is_none())) on:click=move |_|cursor.set(displayed.with_untracked(|p|p.as_ref().ok().and_then(|p|p.after.clone())))>"Next"</button>
            </div>
            {move||match displayed.get(){
                Err(error)=>view!{<div class="state-view"><div class="state-card"><h2>{error}</h2></div></div>}.into_any(),
                Ok(p)=>{
                    let cols=p.weekdays.len().clamp(1,7);
                    let columns=if p.weekdays.is_empty(){7}else{cols};
                    // Irregular weeks retain explicit day names in every cell, without
                    // forcing a seven-day calendar or interpreting tick values in JS.
                    view!{
                        <div class="calendar-grid" style=format!("grid-template-columns:repeat({columns},minmax(0,1fr))")>
                            {p.days.into_iter().map(|day|{
                                let selected=day.moment.clone();
                                let moment=day.moment;
                                view!{<button class="day" class:chosen=move||state.date.with(|v|v.as_ref()==Some(&selected))
                                    disabled=move||state.editor.sketch_at_risk.get()
                                    on:click=move |_|state.inspect(moment.clone())><strong>{day.label}</strong><small>{day.weekday}</small></button>}
                            }).collect_view()}
                        </div>
                        <div class="almanac-foot">{move||state.date.with(|d|d.as_ref().map(|d|format!("Selected: {}@{}",d.axis,d.tick)).unwrap_or_else(||"Choose a day to inspect the historical date.".into()))}</div>
                    }.into_any()
                }
            }}
        </div></div>
    }
}
