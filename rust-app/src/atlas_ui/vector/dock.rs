use super::*;
fn primary(a: AtlasState) -> Option<(String, Item)> {
    let d = a.vector.active()?;
    let e = d.doc.sheet(&a.era.get()).ok()?;
    let id = a.selected.get();
    Some((id.clone(), e.items.get(&id)?.clone()))
}
fn attrs(item: String, i: Item) -> Cmd {
    Cmd::Attributes {
        item,
        name: i.name,
        opacity: i.opacity,
        visible: i.visible,
        locked: i.locked,
        semantic: i.semantic,
    }
}
fn number(label: &'static str, x: RwSignal<f64>) -> impl IntoView {
    view! {<label>{label}<input class:lf-control=true data-surface="well" type="number" step="any" prop:value=move||x.get() on:change=move|ev|x.set(event_target_value(&ev).parse().unwrap_or_default())/></label>}
}
fn field(label: &'static str, x: RwSignal<String>) -> impl IntoView {
    view! {<label>{label}<input class:lf-control=true data-surface="well" prop:value=move||x.get() on:input=move|ev|x.set(event_target_value(&ev))/></label>}
}
fn check(label: &'static str, x: RwSignal<bool>) -> impl IntoView {
    view! {<label><input class:lf-native-choice=true type="checkbox" prop:checked=move||x.get() on:change=move|ev|x.set(event_target_checked(&ev))/>{label}</label>}
}
#[component]
fn Geography(a: AtlasState) -> impl IntoView {
    let v = a.vector;
    let category = RwSignal::new("region".to_string());
    let slug = RwSignal::new(String::new());
    let share = RwSignal::new(false);
    let tolerance = RwSignal::new(0.05);
    let props = RwSignal::new("{}".to_owned());
    let opacity = RwSignal::new(1.);
    let visible = RwSignal::new(true);
    let locked = RwSignal::new(false);
    Effect::new(move |_| {
        if let Some((_, i)) = primary(a) {
            locked.set(i.locked);
            visible.set(i.visible);
            opacity.set(i.opacity);
            if let Some(s) = i.semantic {
                props.set(serde_json::to_string_pretty(&s.properties).unwrap());
                category.set(s.category)
            } else {
                category.set("region".into());
                props.set("{}".into())
            }
        }
    });
    let semantic = move || primary(a).is_some_and(|(_, i)| i.semantic.is_some());
    let apply = move |promote: bool| {
        let Some((item, mut i)) = primary(a) else {
            return;
        };
        if promote || i.semantic.is_some() {
            let properties = match serde_json::from_str(&props.get_untracked()) {
                Ok(p) => p,
                Err(m) => {
                    v.message.set(m.to_string());
                    return;
                }
            };
            let semantic = Semantic {
                category: category.get_untracked(),
                article: i.article().map(str::to_owned),
                properties,
            };
            if promote {
                a.command(Cmd::Promote {
                    item,
                    semantic,
                    tolerance: tolerance.get_untracked(),
                    share: share.get_untracked(),
                });
                return;
            }
            i.semantic = Some(semantic)
        }
        i.name = v.name.get_untracked();
        i.opacity = opacity.get_untracked();
        i.visible = visible.get_untracked();
        i.locked = locked.get_untracked();
        a.command(attrs(item, i))
    };
    view! {
    <div hidden=move||primary(a).is_none()>
    {number("Opacity",opacity)}{check("Visible",visible)}{check("Lock object",locked)}
    {field("Category",category)}
    <details><summary>"Typed properties"</summary>
    <textarea class:lf-control=true data-surface="paper" aria-label="Properties JSON" prop:value=move||props.get() on:input=move|e|props.set(event_target_value(&e))></textarea>
    <small>{r#"{"ports":{"type":"number","value":3}}"#}</small></details>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|apply(false)>"Update object"</button>
    <div hidden=semantic>
    {check("Share matching vertices",share)}{number("Curve tolerance",tolerance)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|apply(true)>"Make Atlas feature"</button>
    </div>
    <div hidden=move||!semantic()>
    <output>{move||{
    let d=v.active()?;let e=d.doc.sheet(&a.era.get()).ok()?;let i=e.items.get(&a.selected.get())?;
    let m=measure(i.shape()?,&e.vertices,d.doc.units_per_pixel);
    Some(format!("{} · {:.3} {} · {:.3} {}²",i.semantic.as_ref()?.category,m.length,d.doc.unit,m.area,d.doc.unit))
    }}</output>
    {field("Article slug",slug)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|{
    let Some((id,mut i))=primary(a)else{return};let Some(d)=v.saved.get_untracked()else{return};let era=a.era.get_untracked();
    a.editor.run(async move{
    let stable:String=a.editor.call("atlas_bind_article",Id{id:&slug.get_untracked()}).await.inspect_err(|m|v.message.set(m.clone()))?;
    i.semantic.as_mut().ok_or("Select a feature")?.article=Some(stable);
    a.send_vector(Request::Edit{map:d.view.map.clone(),expected:d.view.token.clone(),era,command:Box::new(attrs(id,i))}).await
    })
    }>"Bind article"</button>
    <div hidden=move||primary(a).is_none_or(|(_,i)|i.article().is_none())>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|if let Some((_,i))=primary(a){if let Some(id)=i.article(){v.focus.set(false);a.chronology.open_article(id.to_owned())}}>"Open article"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|if let Some((id,mut i))=primary(a){if let Some(s)=&mut i.semantic{s.article=None;a.command(attrs(id,i))}}>"Unlink"</button>
    </div>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|{v.focus.set(false);a.add_validity("feature")}>"Feature validity"</button>
    {move||{a.selected.track();a.era.track();a.historical_target("feature").map(|t|a.chronology.target_events(&t).into_iter().map(|(_,title)|view!{<p>{title}</p>}).collect_view())}}
    </div>
    </div>
    }
}
#[component]
fn Styles(a: AtlasState) -> impl IntoView {
    let v = a.vector;
    let raw = RwSignal::new(String::new());
    let color = RwSignal::new("#54947c".to_string());
    let end = RwSignal::new("#eed390".to_string());
    Effect::new(move |_| {
        let ink = v.ink.get();
        raw.set(serde_json::to_string_pretty(&ink).unwrap());
        if let Paint::Solid { color: c } = ink.fill {
            color.set(c)
        }
    });
    let preset = move |kind: &str| {
        let Some(d) = v.active() else { return };
        let Ok(e) = d.doc.sheet(&a.era.get_untracked()) else {
            return;
        };
        let [x, y, u, w] = e
            .items
            .get(&a.selected.get_untracked())
            .map(|i| scene::bounds(e, i))
            .unwrap_or([
                0.,
                0.,
                d.doc.extent.width.into(),
                d.doc.extent.height.into(),
            ]);
        let c = color.get_untracked();
        let stops = vec![
            v::Stop {
                at: 0.,
                color: c.clone(),
                alpha: 1.,
            },
            v::Stop {
                at: 1.,
                color: end.get_untracked(),
                alpha: 1.,
            },
        ];
        let fill = match kind {
            "None" => Paint::None,
            "Linear" => Paint::Linear {
                start: [x, y],
                end: [u, w],
                stops,
            },
            "Radial" => Paint::Radial {
                center: [(x + u) / 2., (y + w) / 2.],
                radius: (u - x).hypot(w - y) / 2.,
                stops,
            },
            "Hatch" => Paint::Hatch {
                color: c,
                spacing: 12.,
                width: 2.,
                degrees: 45.,
            },
            "Texture" => {
                let Some((asset, size)) = d.doc.assets().first().cloned() else {
                    v.message.set("Add a reference PNG first".into());
                    return;
                };
                Paint::Texture {
                    asset,
                    size,
                    period: [128., 128.],
                }
            }
            _ => Paint::solid(&c),
        };
        v.ink.update(|s| s.fill = fill)
    };
    view! {
    <details><summary>"Paint and labels"</summary>
    <select class:lf-control=true data-surface="well" aria-label="Reusable style" on:change=move|ev|if let Some(d)=v.active(){if let Ok(e)=d.doc.sheet(&a.era.get_untracked()){if let Some(s)=e.styles.get(&event_target_value(&ev)){v.ink.set(s.clone())}}}>
    <option value="">"Load style"</option>
    {move||{let d=v.active()?;let e=d.doc.sheet(&a.era.get()).ok()?;Some(e.styles.iter().map(|(key,s)|view!{<option value=key.clone()>{s.name.clone()}</option>}).collect_view())}}
    </select>
    <label>"Fill"<input class:lf-native-choice=true type="color" prop:value=move||color.get() on:input=move|ev|{color.set(event_target_value(&ev));preset("Solid")}/></label>
    <label>"Second stop"<input class:lf-native-choice=true type="color" prop:value=move||end.get() on:input=move|ev|end.set(event_target_value(&ev))/></label>
    {["None","Solid","Linear","Radial","Hatch","Texture"].into_iter().map(|name|view!{<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|preset(name)>{name}</button>}).collect_view()}
    <label>"Stroke"<input class:lf-native-choice=true type="color" prop:value=move||v.ink.with(|s|match &s.stroke{Paint::Solid{color}=>color.clone(),_=>"#000000".into()}) on:input=move|ev|v.ink.update(|s|s.stroke=Paint::solid(&event_target_value(&ev)))/></label>
    <label>"Width"<input class:lf-control=true data-surface="well" type="number" min="0" step="0.25" prop:value=move||v.ink.with(|s|s.width) on:change=move|ev|v.ink.update(|s|s.width=event_target_value(&ev).parse().unwrap_or(1.))/></label>
    <label><input class:lf-native-choice=true type="checkbox" prop:checked=move||v.ink.with(|s|s.label) on:change=move|ev|v.ink.update(|s|s.label=event_target_checked(&ev))/>"Name label"</label>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|v.ink.update(|s|s.dash=if s.dash.is_empty(){vec![8.,4.]}else{vec![]})>"Toggle dash"</button>
    <select class:lf-control=true data-surface="well" aria-label="Symbol shape" on:change=move|ev|v.ink.update(|s|s.icon=event_target_value(&ev))>
    {["circle","diamond","square","star","mountain","tree","port"].into_iter().map(|name|view!{<option prop:selected=move||v.ink.with(|s|s.icon==name)>{name}</option>}).collect_view()}
    </select>
    <details><summary>"Advanced style"</summary>
    <textarea class:lf-control=true data-surface="paper" aria-label="Style JSON" prop:value=move||raw.get() on:input=move|ev|raw.set(event_target_value(&ev))></textarea>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|match serde_json::from_str(&raw.get_untracked()){Ok(s)=>v.ink.set(s),Err(m)=>v.message.set(m.to_string())}>"Load settings"</button></details>
    {[(false,"Apply style"),(true,"Edit shared style")].into_iter().map(|(shared,title)|view!{<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Style{items:v.selection.get_untracked(),ink:v.ink.get_untracked(),shared})>{title}</button>}).collect_view()}
    </details>
    }
}
#[component]
fn Layers(a: AtlasState) -> impl IntoView {
    let vector_layers_open = expect_context::<crate::panels::Panels>()
        .sections
        .vector_layers;
    let v = a.vector;
    let label = RwSignal::new("Districts".to_string());
    let group = RwSignal::new(String::new());
    let target = move || {
        if group.with_untracked(String::is_empty) {
            Child::new("layer", &a.filter_layer.get_untracked())
        } else {
            Child::new("group", &group.get_untracked())
        }
    };
    let adjust = move |which| {
        let Some(d) = v.active() else { return };
        let Ok(e) = d.doc.sheet(&a.era.get_untracked()) else {
            return;
        };
        let target = target();
        let Some(c) = (if target.kind == "group" {
            &e.groups
        } else {
            &e.layers
        })
        .get(&target.id) else {
            return;
        };
        a.command(Cmd::Container {
            target,
            value: v::ContainerFields {
                name: if which == "Rename" {
                    label.get_untracked()
                } else {
                    c.name.clone()
                },
                visible: c.visible ^ (which == "Show/hide"),
                locked: c.locked ^ (which == "Lock/unlock"),
            },
        })
    };
    view! {
    <label>"Drawing layer"
    <select class:lf-control=true data-surface="well" on:change=move|ev|{a.filter_layer.set(event_target_value(&ev));group.set(String::new())}>
    {move||{
    let d=v.active()?;let e=d.doc.sheet(&a.era.get()).ok()?;
    let mut stack=e.roots.iter().rev().map(|id|(id,0)).collect::<Vec<_>>();let mut options=vec![];
    while let Some((key,depth))=stack.pop(){let l=e.layers.get(key)?;
    let title=format!("{}{}{}{}","· ".repeat(depth),l.name,if l.locked{" 🔒"}else{""},if l.visible{""}else{" (hidden)"});
    options.push(view!{<option value=key.clone() prop:selected=a.filter_layer.get()==*key>{title}</option>});
    stack.extend(l.children.iter().rev().filter(|c|c.kind=="layer").map(|c|(&c.id,depth+1)));
    }
    Some(options.collect_view())
    }}
    </select></label>
    <details class="lf-section" open=move || vector_layers_open.get()><summary on:click=move |ev| crate::panels::toggle_section(vector_layers_open, &ev)>"Layers and groups"</summary>
    {field("New name",label)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Layer{parent:None,name:label.get_untracked()})>"Add layer"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Layer{parent:Some(a.filter_layer.get_untracked()),name:label.get_untracked()})>"Nest layer"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Reparent{item:a.selected.get_untracked(),layer:a.filter_layer.get_untracked()})>"Move object here"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Group{items:v.selection.get_untracked(),name:label.get_untracked()})>"Group selection"</button>
    <select class:lf-control=true data-surface="well" aria-label="Container to edit" on:change=move|ev|group.set(event_target_value(&ev))>
    <option value="">"Current layer"</option>
    {move||{let d=v.active()?;let e=d.doc.sheet(&a.era.get()).ok()?;Some(e.groups.iter().map(|(id,g)|view!{<option value=id.clone() prop:selected=group.get()==*id>{format!("Group · {}",g.name)}</option>}).collect_view())}}
    </select>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||group.with(String::is_empty) on:click=move|_|{a.command(Cmd::Ungroup{id:group.get_untracked()});group.set(String::new())}>"Ungroup"</button>
    {["Rename","Show/hide","Lock/unlock"].into_iter().map(|x|view!{<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|adjust(x)>{x}</button>}).collect_view()}
    {[(true,"Raise"),(false,"Lower")].into_iter().map(|(up,text)|view!{<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Shift{target:target(),up})>{text}</button>}).collect_view()}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|{v.focus.set(false);a.add_validity("layer")}>"Layer validity"</button>
    </details>
    }
}
#[component]
fn Actions(a: AtlasState) -> impl IntoView {
    let v = a.vector;
    let dx = RwSignal::new(0.);
    let dy = RwSignal::new(0.);
    let rot = RwSignal::new(0.);
    let sx = RwSignal::new(1.);
    let sy = RwSignal::new(1.);
    let detach = RwSignal::new(false);
    let ids = move || v.selection.get_untracked();
    view! {
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" hidden=move||v.selection.with(Vec::is_empty) on:click=move|_|a.command(Cmd::Remove{items:ids()})>"Delete"</button>
    <details class="lf-transform" hidden=move||v.selection.with(Vec::is_empty)><summary>"Transform and combine"</summary>
    {number("Move X",dx)}{number("Move Y",dy)}{number("Degrees",rot)}{number("Scale X",sx)}{number("Scale Y",sy)}{check("Detach shared vertices",detach)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|{
    let Some(d)=v.active()else{return};let Ok(e)=d.doc.sheet(&a.era.get_untracked())else{return};
    if let Some((_,i))=primary(a){let [x,y,u,w]=scene::bounds(e,&i);
    a.command(Cmd::Transform{items:ids(),detach:detach.get_untracked(),matrix:path::transform([(x+u)/2.,(y+w)/2.],[dx.get_untracked(),dy.get_untracked()],rot.get_untracked(),[sx.get_untracked(),sy.get_untracked()])})}
    }>"Transform about first"</button>
    {[(true,"Bring forward"),(false,"Send backward")].into_iter().map(|(up,text)|view!{<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Shift{target:Child::new("item",&a.selected.get_untracked()),up})>{text}</button>}).collect_view()}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Duplicate{items:ids(),successor:false})>"Duplicate"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|if confirm("Duplicate geometry into independent features while keeping their article links?"){a.command(Cmd::Duplicate{items:ids(),successor:true})}>"Duplicate with links"</button>
    <p>"Select two territories in order."</p>
    {["union","intersection","subtraction"].into_iter().map(|mode|view!{<button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|if let [x,y]=ids().as_slice(){a.command(Cmd::Boolean{a:x.clone(),b:y.clone(),mode:mode.into()})}else{v.message.set("Select two territories".into())}>{mode}</button>}).collect_view()}
    </details>
    }
}
#[component]
fn Settings(a: AtlasState) -> impl IntoView {
    let v = a.vector;
    let title = RwSignal::new(String::new());
    let name = RwSignal::new("Earlier".to_owned());
    let unit = RwSignal::new(String::new());
    let scale = RwSignal::new(1.);
    Effect::new(move |_| {
        if let Some(d) = v.saved.get() {
            title.set(d.doc.title.clone());
            unit.set(d.doc.unit.clone());
            scale.set(d.doc.units_per_pixel)
        }
    });
    view! {
    <details><summary>"Map, scale and history"</summary>
    {field("Map title",title)}{field("Unit",unit)}{number("Units per pixel",scale)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::Settings{title:title.get_untracked(),unit:unit.get_untracked(),units_per_pixel:scale.get_untracked()})>"Update map"</button>
    {field("Era name",name)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.command(Cmd::ForkEra{name:name.get_untracked()})>"Fork era"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|{v.focus.set(false);a.add_validity("era")}>"Era validity"</button>
    </details>
    <details><summary>"Files and recovery"</summary>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.exchange("png")>"Trace PNG"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.exchange("svg")>"Import SVG"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.exchange("export")>"Export SVG"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.history_vector("copy")>"Save a copy"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|a.history_vector("discard")>"Discard draft"</button>
    </details>
    }
}
#[component]
pub(super) fn Dock(a: AtlasState) -> impl IntoView {
    let properties_open = expect_context::<crate::panels::Panels>()
        .sections
        .vector_properties;
    let page = RwSignal::new(0usize);
    let count = RwSignal::new(0usize);
    Effect::new(move |_| {
        let Some(d) = a.vector.active() else { return };
        let Ok(e) = d.doc.sheet(&a.era.get()) else {
            return;
        };
        let q = a.vector.query.get().to_lowercase();
        count.set(e.items.values().filter(|i| tools::matches(i, &q)).count());
        page.set(0)
    });
    let v = a.vector;
    view! {
    {field("Filter objects",v.query)}
    <select class:lf-control=true data-surface="well" aria-label="Find object" on:change=move|ev|{let id=event_target_value(&ev);if v.knots.with_untracked(Vec::is_empty) {v.mode("Select");}v.select(if id.is_empty(){vec![]}else{vec![id]},a)}>
    <option value="">"Clear selection"</option>
    {move||{
    let d=v.active()?;let e=d.doc.sheet(&a.era.get()).ok()?;let q=v.query.get().to_lowercase();
    Some(e.items.iter().filter(|(_,i)|tools::matches(i,&q)).skip(200*page.get()).take(200).map(|(id,i)|view!{<option value=id.clone() prop:selected=a.selected.get()==*id>{i.name.clone()}</option>}).collect_view())
    }}
    </select>
    <div hidden=move||count.get()<=200>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||page.get()==0 on:click=move|_|page.update(|p|*p=p.saturating_sub(1))>"Previous objects"</button>
    {move||format!("{} / {}",page.get()+1,count.get().div_ceil(200))}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||page.get()+1>=count.get().div_ceil(200) on:click=move|_|page.update(|p|*p+=1)>"Next objects"</button>
    </div>
    {check("Auto labels",v.labels)}
    <fieldset disabled=move||!v.knots.with(Vec::is_empty)||a.historical()||a.editor.busy.get()||v.preview.with(Option::is_some)||v.offer.with(Option::is_some)>
    {check("Snap to geometry",v.snap)}{number("Snap grid (0 off)",v.grid)}
    <Layers a/>
    <details class="lf-section" open=move || properties_open.get()><summary on:click=move |ev| crate::panels::toggle_section(properties_open, &ev)>"Object properties"</summary>
    {field("Name / text",v.name)}
    <Actions a/>
    <Coordinates a/>
    <Geography a/>
    <Styles a/>
    </details>
    <Settings a/>
    </fieldset>
    }
}
// Traverse by logical path order so keyboard editing follows the same ring as pointer editing.
fn vertex(a: AtlasState, ordinal: usize) -> Option<(Point, Option<String>)> {
    let d = a.vector.active()?;
    let e = d.doc.sheet(&a.era.get()).ok()?;
    let i = e.items.get(&a.selected.get())?;
    match &i.geometry {
        Geometry::Geo(shape) => {
            let key = shape.vertices().nth(ordinal)?;
            Some((*e.vertices.get(key)?, Some(key.clone())))
        }
        Geometry::Art(Art::Path { contours, .. }) => {
            Some((contours.iter().flat_map(|c| &c.knots).nth(ordinal)?.p, None))
        }
        _ => None,
    }
}
#[component]
fn Coordinates(a: AtlasState) -> impl IntoView {
    let ordinal = RwSignal::new(0usize);
    let x = RwSignal::new(0.);
    let y = RwSignal::new(0.);
    Effect::new(move |_| {
        a.selected.track();
        ordinal.set(0)
    });
    Effect::new(move |_| {
        if let Some(([u, w], _)) = vertex(a, ordinal.get()) {
            x.set(u);
            y.set(w)
        }
    });
    let apply = move |_| {
        let n = ordinal.get_untracked();
        let Some((p, key)) = vertex(a, n) else { return };
        let point = [x.get_untracked(), y.get_untracked()];
        if let Some(id) = key {
            a.command(Cmd::MoveVertex { id, point });
            return;
        }
        if let Some((
            item,
            Item {
                geometry: Geometry::Art(Art::Path { mut contours, .. }),
                ..
            },
        )) = primary(a)
        {
            let Some(k) = contours.iter_mut().flat_map(|c| &mut c.knots).nth(n) else {
                return;
            };
            for handle in [&mut k.incoming, &mut k.outgoing].into_iter().flatten() {
                for j in 0..2 {
                    handle[j] += point[j] - p[j]
                }
            }
            k.p = point;
            a.command(Cmd::Path { item, contours })
        }
    };
    view! {
    <details hidden=move||vertex(a,0).is_none()>
    <summary>"Node coordinates"</summary>
    <label>"Node number"<input class:lf-control=true data-surface="well" type="number" min="1" prop:value=move||ordinal.get()+1 on:change=move|ev|{
    let n=event_target_value(&ev).parse::<usize>().unwrap_or(1).saturating_sub(1);
    ordinal.set(if vertex(a,n).is_some(){n}else{0})
    }/></label>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||ordinal.get()==0 on:click=move|_|ordinal.update(|n|*n=n.saturating_sub(1))>"Previous node"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||vertex(a,ordinal.get()+1).is_none() on:click=move|_|ordinal.update(|n|*n+=1)>"Next node"</button>
    {number("Node X",x)}{number("Node Y",y)}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=apply>"Move node"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|if let (Some(d),Some((p,_)))=(a.vector.active(),vertex(a,ordinal.get_untracked())){a.camera.update(|c|c.center(p,d.doc.extent))}>"Center node"</button>
    </details>
    }
}
