use leptos::prelude::*;
use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;
use wasm_bindgen_futures::spawn_local;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_namespace = ["window", "__TAURI__", "core"], catch)]
    async fn invoke(command: &str, args: JsValue) -> Result<JsValue, JsValue>;
}
#[derive(Clone, Debug, Serialize, Deserialize)]
struct Article { id: String, body: String }
#[derive(Serialize)]
struct Search { query: String }
#[derive(Serialize)]
struct Save { article: Article, expected: Option<String> }
async fn load(query: String) -> Result<Vec<Article>, String> {
    let args = serde_wasm_bindgen::to_value(&Search{query}).map_err(|e|e.to_string())?;
    let value = invoke("list_articles",args).await.map_err(js_error)?;
    serde_wasm_bindgen::from_value(value).map_err(|e|e.to_string())
}
fn js_error(e: JsValue) -> String { e.as_string().unwrap_or_else(|| format!("{e:?}")) }
fn reload(query: String, articles: RwSignal<Vec<Article>>, status: RwSignal<String>) {
    spawn_local(async move { match load(query).await {
        Ok(v) => articles.set(v), Err(e) => status.set(e)
    }});
}
#[component]
fn App() -> impl IntoView {
    let articles = RwSignal::new(Vec::<Article>::new());
    let query = RwSignal::new(String::new());
    let id = RwSignal::new(String::new());
    let body = RwSignal::new(String::new());
    let expected = RwSignal::new(None::<String>);
    let status = RwSignal::new(String::new());
    let busy = RwSignal::new(false);
    let dirty = Signal::derive(move || match expected.get() {
        Some(old) => old != body.get(),
        None => !id.get().is_empty() || !body.get().is_empty(),
    });
    reload(String::new(),articles,status);
    view! {
        <header>"Loreforge" <small>" · Rust foundation"</small></header>
        <main><aside>
            <input placeholder="Search articles" prop:value=move || query.get()
                on:input=move |e| query.set(event_target_value(&e))/>
            <button on:click=move |_| reload(query.get_untracked(),articles,status)>"Search"</button>
            <button disabled=move || busy.get() || dirty.get()
                on:click=move |_| {id.set(String::new());body.set(String::new());expected.set(None);}>"New article"</button>
            <button disabled=move || busy.get() || dirty.get() on:click=move |_| {
                busy.set(true);
                spawn_local(async move {
                    match invoke("refresh",JsValue::UNDEFINED).await {
                        Ok(_) => { status.set("Index refreshed. Reopen an article to load its latest version.".into()); reload(query.get_untracked(),articles,status); },
                        Err(e) => status.set(js_error(e)),
                    }
                    busy.set(false);
                });
            }>"Refresh disk"</button>
            <For each=move || articles.get() key=|a| (a.id.clone(),a.body.clone()) children=move |a| {
                let label=a.id.clone();
                view! {<button disabled=move || busy.get() || dirty.get() on:click=move |_| {
                    id.set(a.id.clone());body.set(a.body.clone());expected.set(Some(a.body.clone()));status.set(String::new());
                }>{label}</button>}
            }/>
        </aside><section>
            <h1>"Article editor"</h1>
            <input placeholder="article-slug" prop:value=move || id.get()
                disabled=move || expected.get().is_some() || busy.get()
                on:input=move |e| id.set(event_target_value(&e))/>
            <textarea placeholder="# Article title" prop:value=move || body.get()
                disabled=move || busy.get() on:input=move |e| body.set(event_target_value(&e))/>
            <button disabled=move || busy.get() || id.get().is_empty() on:click=move |_| {
                let a=Article{id:id.get_untracked(),body:body.get_untracked()};
                let args=Save{article:a.clone(),expected:expected.get_untracked()};
                busy.set(true);
                spawn_local(async move {
                    match serde_wasm_bindgen::to_value(&args) {
                        Ok(v) => match invoke("save_article",v).await {
                            Ok(_) => {expected.set(Some(a.body));status.set("Saved to Markdown.".into());reload(query.get_untracked(),articles,status);},
                            Err(e) => status.set(js_error(e)),
                        },
                        Err(e) => status.set(e.to_string()),
                    }
                    busy.set(false);
                });
            }>"Save"</button>
            <button disabled=move || busy.get() || !dirty.get() on:click=move |_| {
                if let Some(old)=expected.get_untracked(){body.set(old)}else{id.set(String::new());body.set(String::new())}
            }>"Discard edits"</button>
            <p role="status">{move || status.get()}</p>
            <small>"Markdown files are authoritative. SQLite is a rebuildable local index."</small>
        </section></main>
    }
}
fn main() { mount_to_body(App); }
