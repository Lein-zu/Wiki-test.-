use std::sync::{Arc, Mutex};

use loreforge_core::{
    atlas::{DraftAction, Edit, FeatureLink, MapSummary, OpenMap},
    chronology::{ChronologyAction, ChronologyEdit, OpenChronology},
    git::Direction,
    workspace::Workspaces,
    Article, GitTarget, Outcome, Revision, WorkspaceInfo,
};
use tauri::{ipc::Response, State};
use tauri_plugin_dialog::DialogExt;

pub struct Desktop {
    pub workspaces: Workspaces,
    pub warning: Option<String>,
}

type Shared = Arc<Mutex<Desktop>>;

async fn work<T: Send + 'static>(
    state: State<'_, Shared>,
    generation: Option<u32>,
    operation: impl FnOnce(&mut Desktop) -> Result<T, String> + Send + 'static,
) -> Result<T, String> {
    let shared = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || {
        let mut desktop = shared
            .lock()
            .map_err(|_| "Loreforge state is unavailable.")?;
        if let Some(generation) = generation {
            desktop.workspaces.check_generation(generation)?;
        }
        operation(&mut desktop)
    })
    .await
    .map_err(|e| e.to_string())?
}

#[tauri::command]
pub async fn workspace(
    state: State<'_, Shared>,
) -> Result<(WorkspaceInfo, Option<String>), String> {
    work(state, None, |desktop| {
        Ok((desktop.workspaces.info(), desktop.warning.take()))
    })
    .await
}

#[tauri::command]
pub async fn choose_workspace(
    app: tauri::AppHandle,
    generation: u32,
    state: State<'_, Shared>,
) -> Result<Option<WorkspaceInfo>, String> {
    let selected =
        tauri::async_runtime::spawn_blocking(move || app.dialog().file().blocking_pick_folder())
            .await
            .map_err(|e| e.to_string())?;
    let Some(path) = selected else {
        return Ok(None);
    };
    let path = path.into_path().map_err(|e| e.to_string())?;
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.select(Some(&path)).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn default_workspace(
    generation: u32,
    state: State<'_, Shared>,
) -> Result<WorkspaceInfo, String> {
    work(state, Some(generation), |desktop| {
        desktop.workspaces.select(None)
    })
    .await
}

#[tauri::command]
pub async fn sample_workspace(
    generation: u32,
    reset: bool,
    state: State<'_, Shared>,
) -> Result<WorkspaceInfo, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.open_sample(reset)
    })
    .await
}

#[tauri::command]
pub async fn leave_sample(
    generation: u32,
    state: State<'_, Shared>,
) -> Result<WorkspaceInfo, String> {
    work(state, Some(generation), |desktop| {
        desktop.workspaces.leave_sample()
    })
    .await
}

#[tauri::command]
pub async fn refresh(generation: u32, state: State<'_, Shared>) -> Result<WorkspaceInfo, String> {
    work(state, Some(generation), |desktop| {
        desktop.workspaces.refresh()
    })
    .await
}

#[tauri::command]
pub async fn list_articles(
    generation: u32,
    state: State<'_, Shared>,
    query: String,
) -> Result<Vec<String>, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.search(&query)
    })
    .await
}

#[tauri::command]
pub async fn open_article(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
) -> Result<Article, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.article(&id)
    })
    .await
}

#[tauri::command]
pub async fn backlinks(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
) -> Result<Vec<String>, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.backlinks(&id)
    })
    .await
}

#[tauri::command]
pub async fn article_catalog(
    generation: u32,
    state: State<'_, Shared>,
) -> Result<Vec<loreforge_core::links::ArticleSummary>, String> {
    work(state, Some(generation), |desktop| {
        desktop.workspaces.article_catalog()
    })
    .await
}

#[tauri::command]
pub async fn metadata_index(generation: u32, state: State<'_, Shared>) -> Result<String, String> {
    work(state, Some(generation), |desktop| {
        serde_json::to_string(&desktop.workspaces.metadata_index()?).map_err(|e| e.to_string())
    })
    .await
}

#[tauri::command]
pub async fn edit_metadata_registry(
    generation: u32,
    state: State<'_, Shared>,
    expected: Option<String>,
    edit: String,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.edit_metadata_registry(
            expected,
            serde_json::from_str(&edit).map_err(|e| e.to_string())?,
        )
    })
    .await
}

#[tauri::command]
pub async fn bulk_tags(
    generation: u32,
    state: State<'_, Shared>,
    ids: Vec<String>,
    tag: String,
    add: bool,
    expected: Option<String>,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.bulk_tags(ids, &tag, add, expected)
    })
    .await
}

#[tauri::command]
pub async fn rename_article(
    generation: u32,
    state: State<'_, Shared>,
    from: String,
    to: String,
    expected: String,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.rename_article(&from, &to, expected)
    })
    .await
}

#[tauri::command]
pub async fn save_article(
    generation: u32,
    state: State<'_, Shared>,
    article: Article,
    expected: Option<String>,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.save(article, expected)
    })
    .await
}

#[tauri::command]
pub async fn history(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
) -> Result<Vec<Revision>, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.history(&id)
    })
    .await
}

#[tauri::command]
pub async fn revision(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
    commit: String,
) -> Result<Article, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.revision(&id, &commit)
    })
    .await
}

#[tauri::command]
pub async fn commit_articles(
    generation: u32,
    state: State<'_, Shared>,
    message: String,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.commit_articles(&message)
    })
    .await
}

#[tauri::command]
pub async fn sync(
    generation: u32,
    state: State<'_, Shared>,
    direction: Direction,
    target: GitTarget,
    private_confirmed: bool,
) -> Result<Outcome, String> {
    if matches!(direction, Direction::Push) && !private_confirmed {
        return Err(
            "Confirm that the displayed GitHub repository is private before pushing.".into(),
        );
    }
    work(state, Some(generation), move |desktop| {
        desktop.workspaces.sync(direction, &target)
    })
    .await
}

#[tauri::command]
pub async fn atlas_vector(
    generation: u32,
    state: State<'_, Shared>,
    request: loreforge_core::atlas::vector::Request,
) -> Result<loreforge_core::atlas::vector::View, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.plan_vector(request)
    })
    .await
}
#[tauri::command]
pub async fn atlas_targets(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
) -> Result<loreforge_core::atlas::document::Catalog, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_targets(&id)
    })
    .await
}
#[tauri::command]
pub async fn atlas_maps(
    generation: u32,
    state: State<'_, Shared>,
) -> Result<Vec<MapSummary>, String> {
    work(state, Some(generation), |d| d.workspaces.atlas_maps()).await
}

#[tauri::command]
pub async fn atlas_open(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
) -> Result<OpenMap, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_open(&id)
    })
    .await
}

#[tauri::command]
pub async fn atlas_import(
    app: tauri::AppHandle,
    generation: u32,
    state: State<'_, Shared>,
    title: String,
) -> Result<Option<OpenMap>, String> {
    let selected = tauri::async_runtime::spawn_blocking(move || {
        app.dialog()
            .file()
            .add_filter("PNG image", &["png"])
            .blocking_pick_file()
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(file) = selected else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|e| e.to_string())?;
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_import(&file, title).map(Some)
    })
    .await
}

#[tauri::command]
pub async fn atlas_edit(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
    expected: String,
    edit: Edit,
) -> Result<OpenMap, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_edit(&id, &expected, edit)
    })
    .await
}

#[tauri::command]
pub async fn atlas_action(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
    expected: String,
    action: DraftAction,
) -> Result<Option<OpenMap>, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_action(&id, &expected, action)
    })
    .await
}

#[tauri::command]
pub async fn atlas_delete(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
    expected: String,
) -> Result<(), String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_delete(&id, &expected)
    })
    .await
}

#[tauri::command]
pub async fn atlas_tile(
    generation: u32,
    state: State<'_, Shared>,
    asset: String,
    z: u32,
    x: u32,
    y: u32,
) -> Result<Response, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_tile(&asset, z, x, y).map(Response::new)
    })
    .await
}

#[tauri::command]
pub async fn atlas_links(
    generation: u32,
    state: State<'_, Shared>,
    stable: String,
    offset: usize,
) -> Result<Vec<FeatureLink>, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_links(&stable, offset)
    })
    .await
}

#[tauri::command]
pub async fn atlas_article_slug(
    generation: u32,
    state: State<'_, Shared>,
    stable: String,
) -> Result<String, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_article_slug(&stable)
    })
    .await
}

#[tauri::command]
pub async fn atlas_bind_article(
    generation: u32,
    state: State<'_, Shared>,
    id: String,
) -> Result<String, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.atlas_bind_article(&id)
    })
    .await
}

#[tauri::command]
pub async fn commit_atlas(
    generation: u32,
    state: State<'_, Shared>,
    message: String,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.commit_atlas(&message)
    })
    .await
}

#[tauri::command]
pub async fn chronology_open(
    generation: u32,
    state: State<'_, Shared>,
) -> Result<OpenChronology, String> {
    work(state, Some(generation), |d| d.workspaces.chronology_open()).await
}

#[tauri::command]
pub async fn chronology_edit(
    generation: u32,
    state: State<'_, Shared>,
    expected: String,
    edit: ChronologyEdit,
) -> Result<OpenChronology, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.chronology_edit(&expected, edit)
    })
    .await
}

#[tauri::command]
pub async fn chronology_action(
    generation: u32,
    state: State<'_, Shared>,
    expected: String,
    action: ChronologyAction,
) -> Result<OpenChronology, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.chronology_action(&expected, action)
    })
    .await
}

#[tauri::command]
pub async fn commit_chronology(
    generation: u32,
    state: State<'_, Shared>,
    message: String,
) -> Result<Outcome, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.commit_chronology(&message)
    })
    .await
}

#[cfg(test)]
mod tests {
    use serde_json::{json, Value};
    use tauri::{
        ipc::{CallbackFn, InvokeBody},
        test::{
            get_ipc_response, mock_builder, mock_context, noop_assets, MockRuntime, INVOKE_KEY,
        },
        webview::InvokeRequest,
        WebviewWindow, WebviewWindowBuilder,
    };

    use super::*;

    fn invoke(
        window: &WebviewWindow<MockRuntime>,
        command: &str,
        body: Value,
    ) -> Result<Value, Value> {
        get_ipc_response(
            window,
            InvokeRequest {
                cmd: command.into(),
                callback: CallbackFn(0),
                error: CallbackFn(1),
                url: if cfg!(windows) {
                    "http://tauri.localhost"
                } else {
                    "tauri://localhost"
                }
                .parse()
                .unwrap(),
                body: InvokeBody::Json(body),
                headers: Default::default(),
                invoke_key: INVOKE_KEY.into(),
            },
        )
        .map(|body| body.deserialize().unwrap())
    }

    #[test]
    fn sample_ipc_opens_resets_and_returns_to_the_regular_workspace() {
        let data = tempfile::tempdir().unwrap();
        let (workspaces, warning) = Workspaces::open(data.path()).unwrap();
        let app = mock_builder()
            .manage(Arc::new(Mutex::new(Desktop {
                workspaces,
                warning,
            })))
            .invoke_handler(tauri::generate_handler![
                workspace,
                sample_workspace,
                leave_sample,
                list_articles,
                atlas_maps,
                chronology_open,
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let original = invoke(&window, "workspace", json!({})).unwrap()[0].clone();
        let sample = invoke(
            &window,
            "sample_workspace",
            json!({"generation": original["generation"], "reset": false}),
        )
        .unwrap();
        assert_eq!(sample["is_sample"], true);
        let args = json!({"generation": sample["generation"]});
        let articles = invoke(
            &window,
            "list_articles",
            json!({"generation": args["generation"], "query": ""}),
        )
        .unwrap();
        assert!(articles.as_array().unwrap().len() >= 30);
        assert_eq!(
            invoke(&window, "atlas_maps", args.clone())
                .unwrap()
                .as_array()
                .unwrap()
                .len(),
            2
        );
        assert_eq!(
            invoke(&window, "chronology_open", args.clone()).unwrap()["document"]["calendars"]
                .as_array()
                .unwrap()
                .len(),
            2
        );

        let fresh = invoke(
            &window,
            "sample_workspace",
            json!({"generation": args["generation"], "reset": true}),
        )
        .unwrap();
        assert_ne!(fresh["path"], sample["path"]);
        assert!(invoke(&window, "leave_sample", args).is_err());
        let regular = invoke(
            &window,
            "leave_sample",
            json!({"generation": fresh["generation"]}),
        )
        .unwrap();
        assert_eq!(regular["path"], original["path"]);
        assert_eq!(regular["is_sample"], false);
    }

    #[test]
    fn ipc_roundtrips_articles_and_rejects_stale_writes() {
        let data = tempfile::tempdir().unwrap();
        let (workspaces, warning) = Workspaces::open(data.path()).unwrap();
        let app = mock_builder()
            .manage(Arc::new(Mutex::new(Desktop {
                workspaces,
                warning,
            })))
            .invoke_handler(tauri::generate_handler![
                workspace,
                default_workspace,
                list_articles,
                open_article,
                backlinks,
                article_catalog,
                metadata_index,
                edit_metadata_registry,
                bulk_tags,
                rename_article,
                save_article,
                commit_articles,
                sync,
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let workspace = invoke(&window, "workspace", json!({})).unwrap();
        assert_eq!(workspace[0]["is_default"], true);
        let generation = &workspace[0]["generation"];
        let payload = json!({
            "generation": generation,
            "article": {"id": "vafige", "body": "# Vafige\n[[uon]]"},
            "expected": null,
        });
        assert!(invoke(&window, "save_article", payload.clone()).is_ok());
        assert!(invoke(&window, "save_article", payload)
            .unwrap_err()
            .as_str()
            .unwrap()
            .contains("Conflict"));
        assert_eq!(
            invoke(
                &window,
                "list_articles",
                json!({"generation": generation, "query": "vafige"})
            )
            .unwrap(),
            json!(["vafige"])
        );
        assert_eq!(
            invoke(
                &window,
                "open_article",
                json!({"generation": generation, "id": "vafige"})
            )
            .unwrap()["body"],
            "# Vafige\n[[uon]]"
        );
        assert_eq!(
            invoke(
                &window,
                "backlinks",
                json!({"generation": generation, "id": "uon"})
            )
            .unwrap(),
            json!(["vafige"])
        );
        assert_eq!(
            invoke(
                &window,
                "article_catalog",
                json!({"generation": generation})
            )
            .unwrap()[0]["title"],
            "Vafige"
        );
        let registry: Value = serde_json::from_str(
            invoke(&window, "metadata_index", json!({"generation":generation}))
                .unwrap()
                .as_str()
                .unwrap(),
        )
        .unwrap();
        assert_eq!(registry["articles"][0]["id"], "vafige");
        assert!(invoke(&window,"edit_metadata_registry",json!({"generation":generation,"expected":null,"edit":json!({"op":"create","path":"countries","color":"#123456"}).to_string()})).is_ok());
        assert!(invoke(&window,"edit_metadata_registry",json!({"generation":generation,"expected":null,"edit":json!({"op":"remove","id":"countries"}).to_string()})).is_err());
        assert!(invoke(&window, "rename_article", json!({
            "generation": generation, "from": "vafige", "to": "kingdom", "expected": "# Vafige\n[[uon]]"
        })).is_ok());
        assert_eq!(
            invoke(
                &window,
                "backlinks",
                json!({"generation": generation, "id": "uon"})
            )
            .unwrap(),
            json!(["kingdom"])
        );
        assert!(invoke(
            &window,
            "sync",
            json!({
                "generation": generation,
                "direction": "push",
                "target": {"repository": "Writer/Canon", "branch": "main"},
                "privateConfirmed": false
            })
        )
        .unwrap_err()
        .as_str()
        .unwrap()
        .contains("private"));

        let selected = invoke(
            &window,
            "default_workspace",
            json!({"generation":generation}),
        )
        .unwrap();
        assert_ne!(&selected["generation"], generation);
        for (command, args) in [
            (
                "save_article",
                json!({"generation":generation, "article":{"id":"late","body":"draft"}, "expected":null}),
            ),
            (
                "open_article",
                json!({"generation":generation, "id":"vafige"}),
            ),
            (
                "commit_articles",
                json!({"generation":generation, "message":"late"}),
            ),
            ("default_workspace", json!({"generation":generation})),
        ] {
            assert!(invoke(&window, command, args)
                .unwrap_err()
                .as_str()
                .unwrap()
                .contains("workspace changed"));
        }
        assert!(!data.path().join("world/articles/late.md").exists());
    }
    #[test]
    fn vector_ipc_keeps_preview_private_and_applies_a_shared_delta_once() {
        let data = tempfile::tempdir().unwrap();
        let (workspaces, warning) = Workspaces::open(data.path()).unwrap();
        let app = mock_builder()
            .manage(Arc::new(Mutex::new(Desktop {
                workspaces,
                warning,
            })))
            .invoke_handler(tauri::generate_handler![atlas_vector, default_workspace])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let send = |request: Value| {
            invoke(
                &window,
                "atlas_vector",
                json!({"generation":1,"request":request}),
            )
        };
        let original = send(json!({"action":"practice"})).unwrap();
        let plan = json!({"action":"plan","map":original["map"],"era":"present","expected":original["token"],
           "command":{"op":"move_vertex","id":"b","point":[51.25,1.0]}});
        let p = send(plan.clone()).unwrap();
        assert_eq!(p["vertex"]["owners"], json!(["east", "west"]));
        assert_eq!(p["dirty"], false);
        let apply = json!({"action":"apply","receipt":p["token"]});
        let saved = send(apply.clone()).unwrap();
        assert_eq!(saved["change"], p["change"]);
        assert_eq!(saved["dirty"], true);
        assert!(send(apply).is_err());
        assert!(send(plan).is_err());
        let undo=send(json!({"action":"history","map":saved["map"],"expected":saved["token"],"action_kind":"undo"})).unwrap();
        assert_eq!(undo["dirty"], false);
        let open = json!({"action":"open","map":saved["map"]});
        assert_eq!(send(open.clone()).unwrap()["change"], original["change"]);
        invoke(&window, "default_workspace", json!({"generation":1})).unwrap();
        assert!(send(open).is_err());
    }
    #[test]
    fn atlas_ipc_checks_generation_tokens_and_binary_tiles() {
        let data = tempfile::tempdir().unwrap();
        let png = data.path().join("tiny.png");
        let mut encoder = png::Encoder::new(std::fs::File::create(&png).unwrap(), 2, 2);
        encoder.set_color(png::ColorType::Rgba);
        let mut png_writer = encoder.write_header().unwrap();
        png_writer.write_image_data(&[255; 16]).unwrap();
        png_writer.finish().unwrap();
        let (workspaces, warning) = Workspaces::open(&data.path().join("app")).unwrap();
        let map = workspaces.atlas_import(&png, "Synthetic".into()).unwrap();
        let app = mock_builder()
            .manage(Arc::new(Mutex::new(Desktop {
                workspaces,
                warning,
            })))
            .invoke_handler(tauri::generate_handler![
                atlas_maps,
                atlas_open,
                atlas_edit,
                atlas_action,
                atlas_tile,
                default_workspace
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let list = invoke(&window, "atlas_maps", json!({"generation": 1})).unwrap();
        assert_eq!(list[0]["id"], map.map.id);
        let payload = json!({
            "generation": 1,
            "id": map.map.id,
            "expected": map.token,
            "edit": {"op": "settings", "title": "Edited", "unit": "leagues", "units_per_pixel": 0.25}
        });
        let draft = invoke(&window, "atlas_edit", payload.clone()).unwrap();
        assert_eq!(draft["map"]["title"], "Edited");
        assert_eq!(draft["dirty"], true);
        assert!(invoke(&window, "atlas_edit", payload).is_err());
        let tile = invoke(
            &window,
            "atlas_tile",
            json!({"generation": 1, "asset": map.map.asset, "z": 0, "x": 0, "y": 0}),
        )
        .unwrap();
        assert_eq!(tile[0], 137);
        assert!(invoke(&window, "default_workspace", json!({"generation": 1})).is_ok());
        assert!(invoke(
            &window,
            "atlas_open",
            json!({"generation": 1, "id": map.map.id})
        )
        .is_err());
        assert!(invoke(
            &window,
            "atlas_action",
            json!({
                "generation": 2, "id": map.map.id, "expected": draft["token"], "action": "save"
            })
        )
        .is_ok());
    }
    #[test]
    fn chronology_ipc_serializes_large_dates_and_rejects_stale_generations() {
        let dir = tempfile::tempdir().unwrap();
        let (workspaces, warning) = Workspaces::open(dir.path()).unwrap();
        let app = mock_builder()
            .manage(Arc::new(Mutex::new(Desktop {
                workspaces,
                warning,
            })))
            .invoke_handler(tauri::generate_handler![
                chronology_open,
                chronology_edit,
                chronology_action,
                default_workspace
            ])
            .build(mock_context(noop_assets()))
            .unwrap();
        let window = WebviewWindowBuilder::new(&app, "main", Default::default())
            .build()
            .unwrap();
        let empty = invoke(&window, "chronology_open", json!({"generation":1})).unwrap();
        let payload = json!({
            "generation":1, "expected":empty["token"],
            "edit":{"kind":"event", "event":{
                "id":"first","title":"First light","axis":"world",
                "occurrence":{"kind":"instant","at":{"kind":"exact","date":{
                    "kind":"moment","moment":{"axis":"world","tick":"123456789012345678901"}
                }}}
            }}
        });
        let edited = invoke(&window, "chronology_edit", payload.clone()).unwrap();
        assert!(invoke(&window, "chronology_edit", payload).is_err());
        assert_eq!(edited["dirty"], true);
        assert_eq!(
            edited["document"]["events"][0]["occurrence"]["at"]["date"]["moment"]["tick"],
            "123456789012345678901"
        );
        assert!(invoke(&window, "default_workspace", json!({"generation":1})).is_ok());
        let mut save = json!({"generation":1, "expected":edited["token"], "action":"save"});
        assert!(invoke(&window, "chronology_action", save.clone()).is_err());
        save["generation"] = json!(2);
        assert_eq!(
            invoke(&window, "chronology_action", save).unwrap()["dirty"],
            false
        );
        assert!(dir.path().join("world/chronology.loreforge.json").is_file());
    }
}
#[tauri::command]
pub async fn atlas_vector_file(
    app: tauri::AppHandle,
    generation: u32,
    state: State<'_, Shared>,
    map: String,
    expected: String,
    era: String,
    kind: String,
) -> Result<Option<loreforge_core::atlas::vector::View>, String> {
    let mode = kind.clone();
    let selected = tauri::async_runtime::spawn_blocking(move || {
        let picker = app.dialog().file();
        match mode.as_str() {
            "export" => picker
                .add_filter("SVG", &["svg"])
                .set_file_name("drawing.svg")
                .blocking_save_file(),
            "svg" => picker.add_filter("SVG", &["svg"]).blocking_pick_file(),
            "png" => picker.add_filter("PNG", &["png"]).blocking_pick_file(),
            _ => None,
        }
    })
    .await
    .map_err(|e| e.to_string())?;
    let Some(file) = selected else {
        return Ok(None);
    };
    let file = file.into_path().map_err(|e| e.to_string())?;
    work(state, Some(generation), move |d| {
        d.workspaces
            .vector_file(&map, &expected, &era, &kind, &file)
            .map(Some)
    })
    .await
}
#[tauri::command]
pub async fn atlas_vector_sketch(
    generation: u32,
    state: State<'_, Shared>,
    map: String,
    era: String,
    action: loreforge_core::atlas::vector::SketchAction,
) -> Result<loreforge_core::atlas::vector::SketchState, String> {
    work(state, Some(generation), move |d| {
        d.workspaces.vector_sketch(&map, &era, action)
    })
    .await
}
