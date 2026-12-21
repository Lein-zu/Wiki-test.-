use super::*;
use wasm_bindgen_futures::spawn_local;

#[component]
pub(super) fn Restore(a: AtlasState) -> impl IntoView {
    let v = a.vector;
    let identity = Memo::new(move |_| v.id().map(|id| (id, a.era.get())));
    let ready = RwSignal::new(false);
    let pending = RwSignal::new(false);
    let last = RwSignal::new(v::SketchState {
        digest: None,
        data: None,
    });
    let risk = a.editor.sketch_at_risk;
    Effect::new(move |_| {
        let key = identity.get();
        ready.set(false);
        v.offer.set(None);
        let Some((map, era)) = key.clone() else {
            return;
        };
        spawn_local(async move {
            let result = a
                .editor
                .call::<v::SketchState>(
                    "atlas_vector_sketch",
                    json!({"map":map,"era":era,"action":v::SketchAction::Read}),
                )
                .await;
            if ready.is_disposed() || identity.get_untracked() != key {
                return;
            }
            match result {
                Ok(state) => {
                    v.offer.set(state.data.clone());
                    last.set(state);
                    ready.set(true)
                }
                Err(m) => {
                    v.message.set(format!("Cannot recover sketch: {m}"));
                    risk.set(true)
                }
            }
        })
    });
    Effect::new(move |_| {
        if !ready.get()
            || pending.get()
            || v.offer.with(Option::is_some)
            || v.drag.with(Option::is_some)
        {
            return;
        }
        let Some((map, era)) = identity.get() else {
            return;
        };
        let Some(d) = v.saved.get() else { return };
        let knots = v.knots.get();
        let data = (!knots.is_empty()).then(|| v::SketchData {
            knots,
            origin: d.view.token.clone(),
            name: v.name.get(),
            layer: a.filter_layer.get(),
            tool: v.tool.get(),
        });
        let previous = last.get_untracked();
        if previous.data == data {
            risk.set(false);
            return;
        }
        let action = if let Some(data) = data.clone() {
            v::SketchAction::Replace {
                data,
                previous: previous.digest,
            }
        } else if let Some(previous) = previous.digest {
            v::SketchAction::Clear { previous }
        } else {
            return;
        };
        risk.set(true);
        pending.set(true);
        spawn_local(async move {
            let res = a
                .editor
                .call::<v::SketchState>(
                    "atlas_vector_sketch",
                    json!({"map":map,"era":era,"action":action}),
                )
                .await;
            if pending.is_disposed() {
                return;
            }
            match res {
                Ok(mut out) => {
                    out.data = data;
                    last.set(out)
                }
                Err(msg) => {
                    ready.set(false);
                    v.message.set(format!("Sketch protection failed: {msg}"))
                }
            }
            pending.set(false);
        });
    });
    view! {
    <div hidden=move||v.offer.with(Option::is_none)>
    {move||v.offer.get().map(|s|if v.saved.with(|d|d.as_ref().is_some_and(|d|d.view.token==s.origin)){"Unfinished sketch"}else{"Map changed since sketch. Review recovered coordinates before applying."})}
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move||a.historical() on:click=move|_|if let Some(s)=v.offer.get_untracked(){
    v.tool.set(s.tool);v.name.set(s.name);a.filter_layer.set(s.layer);v.knots.set(s.knots);v.offer.set(None)
    }>"Resume sketch"</button>
    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" on:click=move|_|if confirm("Delete the recovered sketch?"){v.offer.set(None)}>"Discard sketch"</button>
    </div>
    <span hidden=move||!risk.get()>{move||if pending.get(){"Protecting sketch…"}else{"Sketch unsaved. Finish before leaving."}}</span>
    }
}
