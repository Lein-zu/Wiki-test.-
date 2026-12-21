use super::{AtlasState, Editor};
use leptos::prelude::*;
use loreforge_core::{
    metadata::{self, ArticleMetadata, RegistryEdit},
    Outcome,
};
use serde::Serialize;
use serde_json::Value;

#[derive(Serialize)]
struct RegistryRequest {
    expected: Option<String>,
    edit: String,
}
#[derive(Serialize)]
struct BulkRequest {
    ids: Vec<String>,
    tag: String,
    add: bool,
    expected: Option<String>,
}

fn edit_registry(editor: Editor, edit: RegistryEdit) {
    if editor.busy.get_untracked() {
        return;
    }
    let expected = editor.metadata.with_untracked(|i| i.expected.clone());
    editor.run(async move {
        let edit = serde_json::to_string(&edit).map_err(|e| e.to_string())?;
        let outcome: Outcome = editor
            .call("edit_metadata_registry", RegistryRequest { expected, edit })
            .await?;
        editor
            .list()
            .await
            .map_err(|e| format!("{} Refresh failed: {e}", outcome.message))?;
        Ok(outcome.message)
    });
}

fn edit_draft(editor: Editor, change: impl FnOnce(&mut ArticleMetadata) -> Result<(), String>) {
    if editor.busy.get_untracked() {
        return;
    }
    let body = editor.draft.with_untracked(|d| d.body.clone());
    let result = metadata::read(&body).and_then(|mut data| {
        change(&mut data)?;
        metadata::write(&body, &data)
    });
    match result {
        Ok(body) => editor.draft.update(|draft| draft.body = body),
        Err(error) => editor.message.set(error),
    }
}

fn bulk(editor: Editor, tag: String, add: bool) {
    if editor.locked() {
        return;
    }
    let ids = editor.selected.get_untracked().into_iter().collect();
    let expected = editor.metadata.with_untracked(|i| i.expected.clone());
    editor.run(async move {
        let outcome: Outcome = editor
            .call(
                "bulk_tags",
                BulkRequest {
                    ids,
                    tag,
                    add,
                    expected,
                },
            )
            .await?;
        editor
            .list()
            .await
            .map_err(|e| format!("{} Refresh failed: {e}", outcome.message))?;
        let current = editor
            .draft
            .with_untracked(|d| d.expected.as_ref().map(|_| d.id.clone()));
        if let Some(id) = current {
            editor
                .load_article(id)
                .await
                .map_err(|e| format!("{} Reload failed: {e}", outcome.message))?;
        }
        Ok(outcome.index_warning.unwrap_or(outcome.message))
    });
}

#[component]
fn TagSelect(editor: Editor, value: RwSignal<String>, label: &'static str) -> impl IntoView {
    Effect::new(move |_| {
        let selected = value.get_untracked();
        let active = editor.metadata.with(|i| {
            i.registry
                .tags
                .get(&selected)
                .is_some_and(|t| !t.removed && t.redirect.is_none())
        });
        if !selected.is_empty() && !active {
            value.set(String::new());
        }
    });
    view! {
        <label>{label}
            <select class:lf-control=true data-surface="well" aria-label=label prop:value=move || value.get()
                disabled=move || editor.busy.get() || editor.metadata.with(|i| i.issue.is_some())
                on:change=move |e| value.set(event_target_value(&e))>
                <option value="">"Choose tag"</option>
                <For each=move || editor.metadata.with(|i| i.registry.active_tags())
                    key=|item| item.clone()
                    children=move |(id,path)| view! {<option value=id>{path}</option>}/>
            </select>
        </label>
    }
}

#[component]
pub(super) fn MetadataBrowser(editor: Editor, visible: Memo<Vec<String>>) -> impl IntoView {
    let create = RwSignal::new(String::new());
    let color = RwSignal::new("#7c92ad".to_owned());
    let chosen = RwSignal::new(String::new());
    let destination = RwSignal::new(String::new());
    let bulk_tag = RwSignal::new(String::new());
    let locked_registry = move || editor.busy.get() || editor.metadata.with(|i| i.issue.is_some());
    let properties = Memo::new(move |_| {
        editor.metadata.with(|i| {
            i.articles
                .iter()
                .filter_map(|entry| entry.data.as_ref())
                .flat_map(|data| data.properties.keys().cloned())
                .collect::<std::collections::BTreeSet<_>>()
        })
    });
    let generation = Memo::new(move |_| editor.workspace.with(|w| (w.path.clone(), w.generation)));
    Effect::new(move |_| {
        generation.get();
        create.set(String::new());
        chosen.set(String::new());
        destination.set(String::new());
        bulk_tag.set(String::new());
    });
    view! {
        <details class="metadata-controls">
            <summary>"Tags & filters"</summary>
            <p class="metadata-note">"Select multiple paths to require all of them; parent paths include descendants."</p>
            <div class="tag-index">
                <For each=move || editor.metadata.with(metadata::Index::tag_index) key=|item| item.clone()
                    children=move |(path,count)| {
                        let selected=path.clone();
                        let target=path.clone();
                        let label=format!("{path} ({count})");
                        let indent=format!("padding-left: {}rem", (path.matches('/').count().min(5) as f32)*0.45);
                        view! {
                            <label class="metadata-tag-row" style=indent>
                                <input class:lf-native-choice=true type="checkbox" prop:checked=move || editor.filter.with(|f| f.tags.contains(&selected))
                                    on:change=move |e| editor.filter.update(|f| {
                                        if event_target_checked(&e) { f.tags.insert(target.clone()); } else { f.tags.remove(&target); }
                                    })/>
                                {label}
                            </label>
                        }
                    }/>
            </div>
            <label>"Canon status (exact, optional)"
                <input class:lf-control=true data-surface="well" prop:value=move || editor.filter.with(|f| f.canon.clone())
                    on:input=move |e| editor.filter.update(|f| f.canon=event_target_value(&e))/>
            </label>
            <label>"Property"
                <select class:lf-control=true data-surface="well" prop:value=move || editor.filter.with(|f| f.property.clone())
                    on:change=move |e| editor.filter.update(|f| f.property=event_target_value(&e))>
                    <option value="">"Any property"</option>
                    <For each=move || properties.get() key=|p| p.clone() children=move |p| view! {<option value=p.clone()>{p.clone()}</option>}/>
                </select>
            </label>
            <label>"Comparison"
                <select class:lf-control=true data-surface="well" prop:value=move || editor.filter.with(|f| f.operator.clone())
                    on:change=move |e| editor.filter.update(|f| f.operator=event_target_value(&e))>
                    <option value="">"Exists"</option>
                    <option value="missing">"Is missing"</option>
                    <option value="eq">"Equals"</option>
                    <option value="contains">"Contains text"</option>
                    <option value="lt">"Less than"</option>
                    <option value="gt">"Greater than"</option>
                </select>
            </label>
            <label>"Comparison value"
                <input class:lf-control=true data-surface="well" prop:value=move || editor.filter.with(|f| f.value.clone())
                    on:input=move |e| editor.filter.update(|f| f.value=event_target_value(&e))/>
            </label>
            <label>"Sort by property"
                <select class:lf-control=true data-surface="well" prop:value=move || editor.filter.with(|f| f.sort.clone())
                    on:change=move |e| editor.filter.update(|f| f.sort=event_target_value(&e))>
                    <option value="">"Search order"</option>
                    <For each=move || properties.get() key=|p| p.clone() children=move |p| view! {<option value=p.clone()>{p.clone()}</option>}/>
                </select>
            </label>
            <label><input class:lf-native-choice=true type="checkbox" prop:checked=move || editor.filter.with(|f| f.descending)
                on:change=move |e| editor.filter.update(|f| f.descending=event_target_checked(&e))/>"Descending"</label>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move |_| editor.filter.set(metadata::Filter::default())>"Clear filters"</button>
            <span class="metadata-note">{move || format!("{} matching articles", visible.with(Vec::len))}</span>
        </details>
        <details class="metadata-controls">
            <summary>"Manage tags"</summary>
            <p class="metadata-note">{move || editor.metadata.with(|i| i.issue.clone().unwrap_or_default())}</p>
            <label>"Tag name / new path"
                <input class:lf-control=true data-surface="well" placeholder="geography/countries" prop:value=move || create.get() disabled=locked_registry
                    on:input=move |e| create.set(event_target_value(&e))/>
            </label>
            <label>"Tag color"
                <input class:lf-native-choice=true type="color" prop:value=move || color.get() disabled=locked_registry on:input=move |e| color.set(event_target_value(&e))/>
            </label>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || locked_registry() || create.with(String::is_empty)
                on:click=move |_| edit_registry(editor,RegistryEdit::Create{path:create.get_untracked(),color:color.get_untracked()})>"Create tag"</button>
            <TagSelect editor value=chosen label="Manage existing tag"/>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || locked_registry() || chosen.with(String::is_empty) || create.with(String::is_empty)
                on:click=move |_| edit_registry(editor,RegistryEdit::Rename{id:chosen.get_untracked(),path:create.get_untracked()})>"Rename path and descendants"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || locked_registry() || chosen.with(String::is_empty)
                on:click=move |_| edit_registry(editor,RegistryEdit::Color{id:chosen.get_untracked(),color:color.get_untracked()})>"Set color"</button>
            <TagSelect editor value=destination label="Merge into"/>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || locked_registry() || chosen.with(String::is_empty) || destination.with(String::is_empty) || chosen.get()==destination.get()
                on:click=move |_| edit_registry(editor,RegistryEdit::Merge{from:chosen.get_untracked(),into:destination.get_untracked()})>"Merge exact tag"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || locked_registry() || chosen.with(String::is_empty)
                on:click=move |_| edit_registry(editor,RegistryEdit::Remove{id:chosen.get_untracked()})>"Remove exact tag"</button>
            <small>"Removal deactivates the tag on all articles. Descendants remain; former IDs are retained to prevent reuse."</small>
        </details>
        <details class="metadata-controls">
            <summary>{move || format!("Bulk edit ({})",editor.selected.with(|s| s.len()))}</summary>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.selected.update(|s| s.extend(visible.get_untracked()))>"Select matching articles"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.selected.set(Default::default())>"Clear selection"</button>
            <TagSelect editor value=bulk_tag label="Bulk tag"/>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || locked_registry() || bulk_tag.with(String::is_empty) || editor.selected.with(|s| s.is_empty())
                on:click=move |_| bulk(editor,bulk_tag.get_untracked(),true)>"Assign to selected"</button>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || locked_registry() || bulk_tag.with(String::is_empty) || editor.selected.with(|s| s.is_empty())
                on:click=move |_| bulk(editor,bulk_tag.get_untracked(),false)>"Remove from selected"</button>
        </details>
    }
}

fn input_value(kind: &str, value: &Value) -> String {
    if matches!(kind, "text" | "article" | "calendar") {
        value.as_str().unwrap_or_default().into()
    } else {
        serde_json::to_string_pretty(value).unwrap_or_default()
    }
}

#[component]
pub(super) fn MetadataPanel(editor: Editor, atlas: AtlasState) -> impl IntoView {
    let wiki_properties_open = expect_context::<crate::panels::Panels>()
        .sections
        .wiki_properties;
    let data = Memo::new(move |_| editor.draft.with(|d| metadata::read(&d.body)));
    let tag_query = RwSignal::new(String::new());
    let name = RwSignal::new(String::new());
    let kind = RwSignal::new("text".to_owned());
    let value = RwSignal::new(String::new());
    let template = RwSignal::new(String::new());
    let template_name = RwSignal::new(String::new());
    let map_id = RwSignal::new(String::new());
    let maps = RwSignal::new(Vec::<loreforge_core::atlas::MapSummary>::new());
    let atlas_choices = RwSignal::new(Vec::<(String, String)>::new());
    let article_key = Memo::new(move |_| {
        (
            editor.workspace.with(|w| w.generation),
            editor.draft.with(|d| d.id.clone()),
        )
    });
    Effect::new(move |_| {
        article_key.get();
        tag_query.set(String::new());
        name.set(String::new());
        kind.set("text".into());
        value.set(String::new());
        template.set(String::new());
        template_name.set(String::new());
        atlas_choices.set(Vec::new());
        map_id.set(String::new());
        maps.set(Vec::new());
    });
    let disabled = move || editor.busy.get() || data.with(Result::is_err);
    let suggestions = Memo::new(move |_| {
        let query = tag_query.get().to_lowercase();
        editor.metadata.with(|index| {
            index
                .registry
                .active_tags()
                .into_iter()
                .filter(|(_, path)| path.to_lowercase().contains(&query))
                .take(15)
                .collect::<Vec<_>>()
        })
    });
    view! {
           <details class="metadata-panel lf-section" open=move || wiki_properties_open.get()>
               <summary on:click=move |ev| crate::panels::toggle_section(wiki_properties_open, &ev)>"Article metadata"</summary>
               <p class="metadata-note">"Edits below update the article draft. Use Save to write Markdown."</p>
               <p class="metadata-error">{move || data.with(|d| d.as_ref().err().cloned().unwrap_or_default())}</p>
               <label>"Canon status (optional)"
                   <input class:lf-control=true data-surface="well" placeholder="e.g. draft, disputed, confirmed" disabled=disabled
                       prop:value=move || data.with(|d| d.as_ref().ok().and_then(|d| d.canon.clone()).unwrap_or_default())
                       on:change=move |e| {
                           let status=event_target_value(&e).trim().to_owned();
                           edit_draft(editor,|d| { d.canon=(!status.is_empty()).then_some(status); Ok(()) });
                       }/>
               </label>
               <div class="metadata-group">
                   <h3>"Tags"</h3>
                   <div class="metadata-chips">
                       <For each=move || data.with(|d| d.as_ref().map(|d| d.tags.clone()).unwrap_or_default()) key=|id| id.clone()
                           children=move |id| {
                               let label_id=id.clone(); let color_id=id.clone(); let remove=id.clone();
                               view! {
                                   <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" type="button" class="metadata-chip" disabled=disabled
                                       style:border-color=move || editor.metadata.with(|i| i.registry.color(&color_id).to_owned())
                                       on:click=move |_| {
                                           let registry=editor.metadata.with_untracked(|i| i.registry.clone());
                                           edit_draft(editor,|d| {d.remove_tag(&registry,&remove);Ok(())});
                                       }>
                                       {move || editor.metadata.with(|i| i.registry.path(&label_id).map(str::to_owned).unwrap_or_else(|| format!("{label_id} (removed)")))}" ×"
                                   </button>
                               }
                           }/>
                   </div>
                   <label>"Assign tag"
                       <input class:lf-control=true data-surface="well" placeholder="Search tag paths…" disabled=move || disabled() || editor.metadata.with(|i| i.issue.is_some())
                           prop:value=move || tag_query.get() on:input=move |e| tag_query.set(event_target_value(&e))/>
                   </label>
                   <div class="metadata-suggestions">
                       <For each=move || suggestions.get() key=|pair| pair.clone() children=move |(id,path)| {
                           view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || disabled() || editor.metadata.with(|i| i.issue.is_some())
                               on:click=move |_| {
                                   let registry=editor.metadata.with_untracked(|i| i.registry.clone());
                                   edit_draft(editor,|d| d.add_tag(&registry,&id));
                                   tag_query.set(String::new());
                               }>{path}</button>}
                       }/>
                   </div>
                   <small>"Create tags in Manage tags. Click a chip to remove its assignment."</small>
               </div>
               <div class="metadata-group">
                   <h3>"Properties"</h3>
                   <For each=move || data.with(|d| d.as_ref().map(|d| d.properties.clone().into_iter().collect::<Vec<_>>()).unwrap_or_default())
                       key=|(key,v)| (key.clone(),v.to_string()) children=move |(key,property)| {
                           let field=key.clone(); let deletion=key.clone();
                           let property_kind=property.get("type").and_then(Value::as_str).unwrap_or("unknown").to_owned();
                           let display=input_value(&property_kind,property.get("value").unwrap_or(&Value::Null));
                           let edit_kind=property_kind.clone(); let edit_value=display.clone();
                           let known=metadata::PROPERTY_TYPES.contains(&edit_kind.as_str());
                           let reference=if property_kind=="article" {Some(display.clone())} else {None};
                           let atlas_target=if property_kind=="atlas" {serde_json::from_value::<loreforge_core::chronology::AtlasTarget>(property["value"].clone()).ok()} else {None};
                           let check_property=property.clone();
                           view! {
                               <div class="metadata-property">
                                   <div><strong>{key}</strong><small>{format!(" · {property_kind}")}</small><pre>{display}</pre>
                                   <small class="metadata-error">{move || {
                                       let kind=check_property["type"].as_str().unwrap_or("");
                                       let value=&check_property["value"];
                                       match kind {
                                           "article" if !editor.catalog.with(|items| matches!(items.resolver().resolve(value.as_str().unwrap_or("")),loreforge_core::links::Resolution::Found(_))) => "Unresolved article reference",
                                           "calendar" if !editor.metadata.with(|i| i.calendars.iter().any(|c| Some(c.id.as_str())==value.as_str())) => "Unresolved saved calendar",
                                           "date" if !editor.metadata.with(|i| metadata::date_moment(value,&i.calendars).is_some()) => "Date does not resolve in saved calendars",
                                           _ => "",
                                       }
                                   }}</small></div>
                                   <div class="controls">
                                       <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || disabled() || !known
                                           on:click=move |_| {name.set(field.clone());kind.set(edit_kind.clone());value.set(edit_value.clone());}>"Edit"</button>
                                       <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled
                                           on:click=move |_| edit_draft(editor,|d| {d.properties.remove(&deletion);Ok(())})>"Remove"</button>
                                       {reference.map(|target| view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || editor.locked() on:click=move |_| editor.follow(target.clone())>"Open article"</button>})}
                                       {atlas_target.map(|target| view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || editor.locked() on:click=move |_| atlas.open_history_target(target.clone())>"Open feature"</button>})}
                                   </div>
                               </div>
                           }
                       }/>
                   <div class="controls">
                       <label>"Property name"
                           <input class:lf-control=true data-surface="well" disabled=disabled prop:value=move || name.get() on:input=move |e| name.set(event_target_value(&e))/>
                       </label>
                       <label>"Property type"
                           <select class:lf-control=true data-surface="well" disabled=disabled prop:value=move || kind.get() on:change=move |e| {kind.set(event_target_value(&e));value.set(String::new());}>
                               {metadata::PROPERTY_TYPES.iter().map(|t| view! {<option value=*t>{*t}</option>}).collect_view()}
                           </select>
                       </label>
                   </div>
                   <label>"Property value"
                       <textarea class:lf-control=true data-surface="paper" class="metadata-value" disabled=disabled prop:value=move || value.get() on:input=move |e| value.set(event_target_value(&e))/>
                   </label>
                   <small>{move || match kind.get().as_str() {
                       "number"=>"JSON number, e.g. 430000000",
                       "boolean"=>"true or false",
                       "quantity"=>r#"JSON: {"amount": 125, "unit": "km²"}"#,
                       "list"=>r#"JSON array of typed values: [{"type":"text","value":"example"}]"#,
                       "date"=>r#"JSON: {"kind":"civil","calendar":"moon","date":{"rule":"old","year":3211,"day":1,"time":0}} or {"kind":"moment","moment":{"axis":"world","tick":"0"}}"#,
                       "atlas"=>r#"JSON: {"kind":"feature","map":"32-character map ID","era":"present","feature":"id-1"}"#,
                       "article"=>"Article title, slug:slug or id:stable-id. Choose a reference below.",
                       "calendar"=>"Calendar ID; select a saved calendar below.",
                       _=>"Plain text.",
                   }}</small>
                   <Show when=move || kind.get()=="article">
                       <div class="metadata-suggestions">
                           <For each=move || editor.catalog.with(|items| items.suggestions(&value.get()).cloned().collect::<Vec<_>>())
                               key=|a| (a.id.clone(),a.title.clone(),a.stable.clone()) children=move |a| {
                                   let target=a.reference();let label=format!("{} ({})",a.title,a.id);
                                   view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| value.set(target.clone())>{label}</button>}
                               }/>
                       </div>
                   </Show>
                   <Show when=move || kind.get()=="calendar" || kind.get()=="date">
                       <div class="metadata-suggestions">
                           <For each=move || editor.metadata.with(|i| i.calendars.clone()) key=|c| serde_json::to_string(c).unwrap_or_default()
                               children=move |calendar| {
                                   let id=calendar.id.clone();
                                   let date=metadata::anchor_date(&calendar);
                                   view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| {
                                       if kind.get_untracked()=="calendar" {value.set(id.clone());}
                                       else if let Some(date)=&date {value.set(date.to_string());}
                                       else {editor.message.set("This calendar has no valid anchor date.".into());}
                                   }>{calendar.name}</button>}
                               }/>
                       </div>
                   </Show>
                   <Show when=move || kind.get()=="atlas">
                       <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || editor.busy.get() on:click=move |_| editor.run(async move {
                           maps.set(editor.empty("atlas_maps").await?);
                           Ok("Maps loaded.".into())
                       })>"Browse maps"</button>
                       <div class="metadata-suggestions">
                           <For each=move || maps.get() key=|m| m.id.clone() children=move |map| {
                               let id=map.id.clone();
                               view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || editor.busy.get() on:click=move |_| map_id.set(id.clone())>{map.title}</button>}
                           }/>
                       </div>
                       <div class="controls">
                           <input class:lf-control=true data-surface="well" aria-label="Atlas map identity" placeholder="Map ID" prop:value=move || map_id.get() on:input=move |e| map_id.set(event_target_value(&e))/>
                           <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || editor.busy.get() || !loreforge_core::atlas::stable_id(&map_id.get())
                               on:click=move |_| {
                                   let id=map_id.get_untracked();
                                   editor.run(async move {
                                       #[derive(Serialize)] struct Request {id:String}
                                       #[derive(serde::Deserialize)]struct Catalog{id:String,eras:Vec<Row>}
    #[derive(serde::Deserialize)]struct Row{id:String,name:String,features:std::collections::BTreeMap<String,Feature>}
    #[derive(serde::Deserialize)]struct Feature{name:String}
    let map:Catalog=editor.call("atlas_targets",Request{id}).await?;
                                       let map_id=map.id.clone();
                                       let mut choices=Vec::new();
                                       for era in &map.eras {
                                           for (id,feature) in &era.features {
                                               choices.push((format!("{} · {}",era.name,feature.name),serde_json::json!({"kind":"feature","map":map_id,"era":era.id,"feature":id}).to_string()));
                                           }
                                       }
                                       atlas_choices.set(choices);
                                       Ok("Atlas features loaded.".into())
                                   });
                               }>"Load map features"</button>
                       </div>
                       <div class="metadata-suggestions">
                           <For each=move || atlas_choices.get() key=|pair| pair.clone() children=move |(label,target)| view! {<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=disabled on:click=move |_| value.set(target.clone())>{label}</button>}/>
                       </div>
                   </Show>
                   <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || disabled() || name.with(String::is_empty) on:click=move |_| {
                       match metadata::property_from_input(&kind.get_untracked(),&value.get_untracked()) {
                           Ok(property)=>edit_draft(editor,|d| metadata::set_property(d,name.get_untracked(),property)),
                           Err(error)=>editor.message.set(error),
                       }
                   }>"Set property in draft"</button>
               </div>
               <div class="metadata-group">
                   <h3>"Property templates"</h3>
                   <label>"Template"
                       <select class:lf-control=true data-surface="well" aria-label="Template" prop:value=move || template.get() disabled=disabled on:change=move |e| template.set(event_target_value(&e))>
                           <option value="">"Choose template"</option>
                           <For each=move || editor.metadata.with(|i| i.registry.templates.keys().cloned().collect::<Vec<_>>())
                               key=|name| name.clone() children=move |name| view! {<option value=name.clone()>{name.clone()}</option>}/>
                       </select>
                   </label>
                   <div class="controls">
                       <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || disabled() || template.with(String::is_empty)
                           on:click=move |_| {
                               if let Some(t)=editor.metadata.with_untracked(|i| i.registry.templates.get(&template.get_untracked()).cloned()) {
                                   edit_draft(editor,|d| {d.apply_template(&t);Ok(())});
                               }
                           }>"Apply missing properties"</button>
                       <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" type="button" disabled=move || disabled() || template.with(String::is_empty) || editor.metadata.with(|i| i.issue.is_some())
                           on:click=move |_| edit_registry(editor,RegistryEdit::RemoveTemplate{name:template.get_untracked()})>"Delete template"</button>
                   </div>
                   <label>"New template name"
                       <input class:lf-control=true data-surface="well" disabled=disabled prop:value=move || template_name.get() on:input=move |e| template_name.set(event_target_value(&e))/>
                   </label>
                   <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" disabled=move || disabled() || template_name.with(String::is_empty) || editor.metadata.with(|i| i.issue.is_some())
                       on:click=move |_| {
                           if let Ok(d)=data.get_untracked() {
                               edit_registry(editor,RegistryEdit::PutTemplate{name:template_name.get_untracked(),properties:d.properties});
                           }
                       }>"Save / replace template from properties"</button>
               </div>
           </details>
       }
}
