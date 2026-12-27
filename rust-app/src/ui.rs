use std::{collections::BTreeSet, future::Future};

mod metadata_panel;
mod tutorials;
use crate::presentation::{Frame, Icon, Layout};
use metadata_panel::{MetadataBrowser, MetadataPanel};
use tutorials::TutorialControls;

use leptos::prelude::*;
use loreforge_core::{
    links::{self, ArticleSummary, Resolution},
    markdown, metadata, Article, GitTarget, Outcome, Revision, WorkspaceInfo,
};
use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use web_sys::Element;

use crate::{
    api,
    atlas_ui::{ArticleMapLinks, AtlasPanel, AtlasState},
    chronology_ui::{ArticleEvents, ChronologyPanel, ChronologyState},
};

#[derive(Clone, Default)]
struct Draft {
    id: String,
    body: String,
    expected: Option<String>,
}

impl Draft {
    fn dirty(&self) -> bool {
        self.expected.as_ref().map_or_else(
            || !self.id.is_empty() || !self.body.is_empty(),
            |original| original != &self.body,
        )
    }
}

#[derive(Clone, Copy)]
pub(crate) struct Editor {
    draft: RwSignal<Draft>,
    pub(crate) workspace: RwSignal<WorkspaceInfo>,
    search: RwSignal<String>,
    articles: RwSignal<Vec<String>>,
    backlinks: RwSignal<Vec<String>>,
    catalog: RwSignal<links::Lookup>,
    pub(crate) metadata: RwSignal<metadata::Index>,
    filter: RwSignal<metadata::Filter>,
    selected: RwSignal<BTreeSet<String>>,
    back: RwSignal<Vec<String>>,
    forward: RwSignal<Vec<String>>,
    history: RwSignal<Option<Vec<Revision>>>,
    pub(crate) message: RwSignal<String>,
    pub(crate) busy: RwSignal<bool>,
    pub(crate) atlas_active: RwSignal<bool>,
    pub(crate) chronology_active: RwSignal<bool>,
    pub(crate) chronology_at_risk: RwSignal<bool>,
    pub(crate) preview_pending: RwSignal<bool>,
    pub(crate) sketch_at_risk: RwSignal<bool>,
    pub(crate) atlas_epoch: RwSignal<u32>,
    private_confirmed: RwSignal<bool>,
    pub(crate) auxiliary: RwSignal<&'static str>,
    pub(crate) calendar_mode: RwSignal<bool>,
    pub(crate) vector_requested: RwSignal<bool>,
    reading_edit: RwSignal<bool>,
}

impl Editor {
    fn new() -> Self {
        Self {
            draft: RwSignal::new(Draft::default()),
            workspace: RwSignal::new(WorkspaceInfo::default()),
            search: RwSignal::new(String::new()),
            articles: RwSignal::new(Vec::new()),
            backlinks: RwSignal::new(Vec::new()),
            catalog: RwSignal::new(links::Lookup::default()),
            metadata: RwSignal::new(metadata::Index::default()),
            filter: RwSignal::new(metadata::Filter::default()),
            selected: RwSignal::new(BTreeSet::new()),
            back: RwSignal::new(Vec::new()),
            forward: RwSignal::new(Vec::new()),
            history: RwSignal::new(None),
            message: RwSignal::new(String::new()),
            busy: RwSignal::new(false),
            atlas_active: RwSignal::new(false),
            chronology_active: RwSignal::new(false),
            chronology_at_risk: RwSignal::new(false),
            sketch_at_risk: RwSignal::new(false),
            preview_pending: RwSignal::new(false),
            atlas_epoch: RwSignal::new(0),
            private_confirmed: RwSignal::new(false),
            auxiliary: RwSignal::new(""),
            calendar_mode: RwSignal::new(false),
            vector_requested: RwSignal::new(false),
            reading_edit: RwSignal::new(false),
        }
    }

    pub(crate) fn locked(self) -> bool {
        self.busy.get()
            || self.preview_pending.get()
            || self.sketch_at_risk.get()
            || self.chronology_at_risk.get()
            || self.draft.with(Draft::dirty)
    }

    pub(crate) fn run(self, work: impl Future<Output = Result<String, String>> + 'static) {
        if self.busy.get_untracked() {
            return;
        }
        self.busy.set(true);
        self.message.set(String::new());
        spawn_local(async move {
            self.message.set(match work.await {
                Ok(message) | Err(message) => message,
            });
            self.busy.set(false);
        });
    }

    pub(crate) async fn call<T: DeserializeOwned>(
        self,
        command: &str,
        args: impl Serialize,
    ) -> Result<T, String> {
        #[derive(Serialize)]
        struct Scoped<T> {
            generation: u32,
            #[serde(flatten)]
            args: T,
        }
        let generation = self.workspace.with_untracked(|info| info.generation);
        api::call(command, Scoped { generation, args }).await
    }

    pub(crate) async fn empty<T: DeserializeOwned>(self, command: &str) -> Result<T, String> {
        self.call(command, std::collections::BTreeMap::<String, String>::new())
            .await
    }

    async fn search_articles(self) -> Result<(), String> {
        let query = self.search.get_untracked();
        self.articles
            .set(self.call("list_articles", Query { query }).await?);
        Ok(())
    }
    async fn list(self) -> Result<(), String> {
        self.catalog
            .set(links::Lookup::new(self.empty("article_catalog").await?));
        self.search_articles().await?;
        let raw: String = self.empty("metadata_index").await?;
        let index: metadata::Index = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        self.selected.update(|selected| {
            if !selected.is_empty() {
                let ids: BTreeSet<_> = index.articles.iter().map(|item| &item.id).collect();
                selected.retain(|id| ids.contains(id));
            }
        });
        if self.filter.with_untracked(|f| !f.tags.is_empty()) && index.issue.is_none() {
            let paths = index.tag_index();
            self.filter
                .update(|f| f.tags.retain(|tag| paths.iter().any(|(p, _)| p == tag)));
        }
        self.metadata.set(index);
        Ok(())
    }

    pub(crate) fn reset_draft(self) {
        self.reading_edit.set(true);
        self.draft.set(Draft::default());
        self.backlinks.set(Vec::new());
        self.history.set(None);
    }

    fn set_workspace(self, workspace: WorkspaceInfo) {
        if self
            .workspace
            .with_untracked(|previous| previous.generation != workspace.generation)
        {
            self.search.set(String::new());
        }
        self.workspace.set(workspace);
        self.atlas_epoch.update(|n| *n = n.wrapping_add(1));
        self.private_confirmed.set(false);
        self.articles.set(Vec::new());
        self.catalog.set(links::Lookup::default());
        self.metadata.set(metadata::Index::default());
        self.filter.set(metadata::Filter::default());
        self.selected.set(BTreeSet::new());
        self.back.set(Vec::new());
        self.forward.set(Vec::new());
        self.reset_draft();
    }

    fn open(self, id: String) {
        if self.draft.with_untracked(Draft::dirty) {
            self.message
                .set("Save or discard the current draft before following a link.".into());
            return;
        }
        self.run(async move {
            self.open_now(id).await?;
            Ok(String::new())
        });
    }

    fn current_route(self) -> Option<String> {
        self.draft.with_untracked(|draft| {
            draft
                .expected
                .as_ref()
                .map(|body| ArticleSummary::from_markdown(&draft.id, body).reference())
        })
    }

    pub(crate) async fn open_now(self, id: String) -> Result<(), String> {
        self.open_checked(id, None).await
    }

    pub(crate) async fn open_stable(self, stable: &str) -> Result<(), String> {
        let id = self.stable_slug(stable).await?;
        self.open_checked(id, Some(stable)).await
    }

    async fn stable_slug(self, stable: &str) -> Result<String, String> {
        self.call("atlas_article_slug", serde_json::json!({"stable":stable}))
            .await
    }

    async fn open_checked(self, id: String, stable: Option<&str>) -> Result<(), String> {
        let previous = self.current_route();
        let same = self.draft.with_untracked(|draft| draft.id == id);
        self.load_checked(id, stable).await?;
        if !same {
            if let Some(previous) = previous {
                self.back.update(|items| items.push(previous));
            }
            self.forward.set(Vec::new());
        }
        Ok(())
    }

    fn navigate(self, backwards: bool) {
        if self.locked() {
            return;
        }
        let (from, to) = if backwards {
            (self.back, self.forward)
        } else {
            (self.forward, self.back)
        };
        let Some(target) = from.with_untracked(|items| items.last().cloned()) else {
            return;
        };
        self.run(async move {
            let stable = target.strip_prefix("id:");
            let id = if let Some(stable) = stable {
                self.stable_slug(stable).await?
            } else {
                self.catalog.with_untracked(|catalog| {
                    match catalog.resolver().resolve(&target) {
                        Resolution::Found(article) => Ok(article.id.clone()),
                        _ => Err(
                            "History target no longer resolves. Refresh disk to reset history."
                                .to_owned(),
                        ),
                    }
                })?
            };
            let previous = self.current_route();
            self.load_checked(id, stable).await?;
            from.update(|items| {
                items.pop();
            });
            if let Some(previous) = previous {
                to.update(|items| items.push(previous));
            }
            Ok(String::new())
        });
    }

    fn follow(self, target: String) {
        if self.locked() {
            self.message
                .set("Save or discard edits before following a link.".into());
            return;
        }
        self.run(async move {
            let target=target.trim();
            if let Some(stable)=target.strip_prefix("id:"){
                self.open_stable(stable).await?;
                return Ok(String::new());
            }
            let resolved = self.catalog.with_untracked(|catalog| match catalog.resolver().resolve(target) {
                Resolution::Found(article) => Ok(Some(article.id.clone())),
                Resolution::Missing => Ok(None),
                Resolution::Ambiguous => Err("Ambiguous link. Use autocomplete to select a specific article by slug or identity.".to_owned()),
            })?;
            if let Some(id) = resolved {
                self.open_now(id).await?;
                return Ok(String::new());
            }
            let name = target.strip_prefix("slug:").unwrap_or(target);
            let mut id = links::suggested_slug(target).unwrap_or_default();
            if self.catalog.with_untracked(|catalog| catalog.iter().any(|a| a.id == id)) {
                id.clear();
            }
            let body = links::with_alias(&format!("# {name}\n"), name);
            if let Some(previous) = self.current_route() {
                self.back.update(|items| items.push(previous));
            }
            self.forward.set(Vec::new());
            self.reset_draft();
            self.draft.set(Draft { id, body, expected: None });
            Ok("New article draft. Choose a unique slug and save to resolve the link.".into())
        });
    }

    fn rename(self, to: String) {
        if self.locked() {
            return;
        }
        let draft = self.draft.get_untracked();
        let Some(expected) = draft.expected else {
            return;
        };
        self.run(async move {
            let outcome: Outcome = self
                .call(
                    "rename_article",
                    Rename {
                        from: draft.id,
                        to: to.clone(),
                        expected,
                    },
                )
                .await?;
            self.reset_draft();
            self.list().await?;
            self.load_article(to).await?;
            Ok(outcome.index_warning.unwrap_or(outcome.message))
        });
    }

    async fn load_article(self, id: String) -> Result<(), String> {
        self.load_checked(id, None).await
    }
    async fn load_checked(self, id: String, stable: Option<&str>) -> Result<(), String> {
        let article: Article = self.call("open_article", Id { id: &id }).await?;
        let summary = ArticleSummary::from_markdown(&id, &article.body);
        let changed = match stable {
            Some(expected) => summary.stable.as_deref() != Some(expected),
            None => self.catalog.with_untracked(|items| {
                items.iter().find(|a| a.id == id).is_some_and(|a| {
                    a.title != summary.title
                        || a.aliases != summary.aliases
                        || a.stable != summary.stable
                })
            }),
        };
        if changed {
            return Err(
                "Article identity or names changed on disk. Refresh disk before navigating.".into(),
            );
        }
        self.auxiliary.set("");
        self.reading_edit.set(false);
        self.draft.set(Draft {
            id,
            expected: Some(article.body.clone()),
            body: article.body,
        });
        self.history.set(None);
        self.backlinks.set(Vec::new());
        self.atlas_active.set(false);
        self.chronology_active.set(false);
        self.load_backlinks().await
    }

    pub(crate) fn article_bound(self, slug: &str) {
        if self.draft.with_untracked(|d| d.id == slug && !d.dirty()) {
            self.reset_draft();
        }
    }

    async fn load_backlinks(self) -> Result<(), String> {
        let id = self.draft.with_untracked(|draft| draft.id.clone());
        self.backlinks
            .set(self.call("backlinks", Id { id: &id }).await?);
        Ok(())
    }

    fn save(self) {
        let draft = self.draft.get_untracked();
        self.run(async move {
            let body = links::with_alias(&draft.body, &draft.id);
            if !links::has_alias(&body, &draft.id) {
                return Err(
                    "Close unfinished Markdown blocks before saving the article slug.".into(),
                );
            }
            let id = draft.id.clone();
            let outcome: Outcome = self
                .call(
                    "save_article",
                    Save {
                        article: Article {
                            id: draft.id,
                            body: body.clone(),
                        },
                        expected: draft.expected,
                    },
                )
                .await?;
            self.draft.update(|current| {
                current.body = body.clone();
                current.expected = Some(body);
            });
            self.history.set(None);
            // Read the persisted article, including metadata added by storage.
            let saved: Article = self.call("open_article", Id { id: &id }).await?;
            self.draft.update(|draft| {
                draft.expected = Some(saved.body.clone());
                draft.body = saved.body;
            });
            if let Some(warning) = outcome.index_warning {
                return Ok(warning);
            }
            self.list()
                .await
                .map_err(|e| format!("Markdown saved. Could not list articles: {e}"))?;
            self.load_backlinks()
                .await
                .map_err(|e| format!("Markdown saved. Could not load backlinks: {e}"))?;
            Ok(outcome.message)
        });
    }

    fn sync(self, direction: &'static str) {
        let Some(target) = self.workspace.with_untracked(|info| info.git.clone()) else {
            return;
        };
        let private_confirmed = self.private_confirmed.get_untracked();
        self.private_confirmed.set(false);
        self.run(async move {
            let outcome: Outcome = self
                .call(
                    "sync",
                    Sync {
                        direction,
                        target,
                        private_confirmed,
                    },
                )
                .await?;
            if direction == "pull" {
                self.atlas_epoch.update(|n| *n = n.wrapping_add(1));
                self.articles.set(Vec::new());
                self.catalog.set(links::Lookup::default());
                self.metadata.set(metadata::Index::default());
                self.filter.set(metadata::Filter::default());
                self.selected.set(BTreeSet::new());
                self.back.set(Vec::new());
                self.forward.set(Vec::new());
                self.reset_draft();
            }
            if let Some(warning) = outcome.index_warning {
                return Ok(warning);
            }
            self.list()
                .await
                .map_err(|e| format!("{} Could not list articles: {e}", outcome.message))?;
            Ok(outcome.message)
        });
    }
}

#[derive(Serialize)]
struct Id<'a> {
    id: &'a str,
}

#[derive(Serialize)]
struct RevisionRequest<'a> {
    id: &'a str,
    commit: &'a str,
}

#[derive(Serialize)]
struct Rename {
    from: String,
    to: String,
    expected: String,
}

#[derive(Serialize)]
struct Save {
    article: Article,
    expected: Option<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Sync {
    direction: &'static str,
    target: GitTarget,
    private_confirmed: bool,
}

#[derive(Serialize)]
struct Query {
    query: String,
}

#[derive(Serialize)]
struct CommitMessage {
    message: String,
}

fn initialize_workspace(editor: Editor) {
    editor.run(async move {
        let (workspace, warning) =
            api::empty::<(WorkspaceInfo, Option<String>)>("workspace").await?;
        editor.set_workspace(workspace);
        editor.reading_edit.set(false);
        if let Err(e) = editor.list().await {
            return Err(format!(
                "{} Cannot build the article list. Check the workspace and refresh disk. {e}",
                warning.unwrap_or_default()
            ));
        }
        Ok(warning.unwrap_or_default())
    });
}

// Re-evaluate the active list on every Tab. Filtering and busy state can
// remove the last command without remounting the dialog.
fn cycle_menu(event: web_sys::KeyboardEvent) {
    if event.key() != "Tab" {
        return;
    }
    let Some(dialog) = event
        .current_target()
        .and_then(|node| node.dyn_into::<Element>().ok())
    else {
        return;
    };
    let Ok(nodes) = dialog.query_selector_all("button:not([hidden]):enabled, input:enabled") else {
        return;
    };
    let current = document().active_element();
    let order = (0..nodes.length())
        .filter_map(|i| nodes.item(i)?.dyn_into::<web_sys::HtmlElement>().ok())
        .collect::<Vec<_>>();
    if order.is_empty() {
        return;
    }
    let i = order
        .iter()
        .position(|el| current.as_ref() == Some(el.as_ref()));
    let n = order.len();
    let next = if event.shift_key() {
        (i.unwrap_or(0) + n - 1) % n
    } else {
        i.map_or(0, |i| (i + 1) % n)
    };
    event.prevent_default();
    let _ = order[next].focus();
}

#[component]
pub fn App() -> impl IntoView {
    let editor = Editor::new();
    let chronology = ChronologyState::new(editor);
    let atlas = AtlasState::new(editor, chronology);
    let visible_articles = Memo::new(move |_| {
        editor.articles.with(|ids| {
            editor.metadata.with(|index| {
                editor
                    .filter
                    .with(|filter| metadata::filtered(ids, index, filter))
            })
        })
    });
    let pending = Memo::new(move |_| editor.locked());
    Effect::new(move |_| {
        let pending = pending.get();
        spawn_local(async move {
            if let Err(error) = api::call::<()>(
                "editor_pending",
                std::collections::BTreeMap::from([("pending", pending)]),
            )
            .await
            {
                editor.message.set(format!(
                    "Could not update the window close warning: {error}"
                ));
            }
        });
    });
    initialize_workspace(editor);
    if tutorials::first_visit() {
        editor.auxiliary.set("Onboarding");
    }
    let layout = Layout::new(Signal::derive(move || {
        editor.workspace.with(|w| w.path.clone())
    }));
    provide_context(layout);
    let route = move || {
        let additional = editor.auxiliary.get();
        if !additional.is_empty() {
            additional
        } else if editor.atlas_active.get() {
            if editor.vector_requested.get() {
                "Vector"
            } else {
                "Atlas"
            }
        } else if editor.chronology_active.get() {
            if editor.calendar_mode.get() {
                "Calendars"
            } else {
                "Timeline"
            }
        } else {
            "Wiki"
        }
    };
    let nav = move |name: &'static str| match name {
        "Workspace" | "Settings" | "Onboarding" => {
            if !editor.locked() {
                editor.auxiliary.set(name);
            }
        }
        "Wiki" => {
            if editor.busy.get_untracked()
                || editor.preview_pending.get_untracked()
                || editor.sketch_at_risk.get_untracked()
                || editor.chronology_at_risk.get_untracked()
            {
                return;
            }
            editor.auxiliary.set("");
            editor.atlas_active.set(false);
            editor.chronology_active.set(false);
        }
        "Atlas" | "Vector" => {
            if editor.locked() {
                return;
            }
            editor.vector_requested.set(name == "Vector");
            atlas.enter();
        }
        "Timeline" | "Calendars" => {
            if editor.locked() {
                return;
            }
            chronology.enter(None);
            editor.calendar_mode.set(name == "Calendars");
        }
        _ => {}
    };
    const MODULES: [(&str, &str); 8] = [
        ("Wiki", "book"),
        ("Atlas", "map"),
        ("Vector", "vector"),
        ("Timeline", "timeline"),
        ("Calendars", "calendar"),
        ("Workspace", "folder"),
        ("Settings", "settings"),
        ("Onboarding", "compass"),
    ];
    let menu = RwSignal::new("");
    // Show disposes the panel, scrim and their listeners when a menu closes.
    // Stop the native click before it can bubble through those released callbacks.
    let close_menu = move |event: web_sys::MouseEvent| {
        event.stop_propagation();
        menu.set("");
    };
    let query = RwSignal::new(String::new());
    let command_input = NodeRef::<leptos::html::Input>::new();
    let dismiss = NodeRef::<leptos::html::Button>::new();
    let trigger = StoredValue::new_local(None::<web_sys::HtmlElement>);
    let open_menu = move |name: &'static str| {
        if menu.get_untracked().is_empty() {
            trigger.set_value(document().active_element().and_then(|e| e.dyn_into().ok()));
        }
        query.set(String::new());
        menu.set(name);
    };
    Effect::new(move |_| match menu.get() {
        "" => {
            if let Some(node) = trigger.get_value() {
                trigger.set_value(None);
                let _ = node.focus();
            }
        }
        "Commands" => {
            if let Some(node) = command_input.get() {
                let _ = node.focus();
            }
        }
        _ => {
            if let Some(node) = dismiss.get() {
                let _ = node.focus();
            }
        }
    });
    let enabled = move |name: &str| {
        if name == "Wiki" {
            !editor.busy.get()
                && !editor.preview_pending.get()
                && !editor.sketch_at_risk.get()
                && !editor.chronology_at_risk.get()
        } else {
            !editor.locked()
        }
    };
    view! {
        <div id="app" class:compact=move || layout.preferences.with(|p|p.compact)
            class:opaque-materials=move || layout.preferences.with(|p|p.opaque)
            class:reduce-motion=move || layout.preferences.with(|p|p.motion)
            style=move || if layout.preferences.with(|p|p.paper=="Times New Roman") {"--editor:'Times New Roman',serif"} else {""}
            on:keydown=move |ev:web_sys::KeyboardEvent| {
                if (ev.ctrl_key()||ev.meta_key()) && ev.key().eq_ignore_ascii_case("k") {
                    ev.prevent_default();open_menu("Commands");
                } else if ev.key()=="Escape" && !menu.get_untracked().is_empty() {ev.stop_propagation();menu.set("");}
            }>
            <div class="desktop-content" inert=move || !menu.get().is_empty()>
            <header class="titlebar">
                <div class="brand"><img src="assets/mark.svg" alt=""/><strong>"Loreforge"</strong><span class="title-divider"></span>
                    <span>{move || editor.workspace.with(|w| if w.is_sample {"Sere Basin".into()} else {w.path.rsplit(['/', '\\']).find(|p|!p.is_empty()).unwrap_or("Local").to_owned()})}</span>
                </div>
                <div class="title-center">{route}</div>
                <div class="window-controls">
                    <button class="flat icon" aria-label="Toggle concentration mode" aria-pressed=move || layout.focused().to_string() on:click=move |_|layout.concentration()><Icon name="focus"/></button>
                    <button class="flat icon" aria-label="Toggle compact window" aria-pressed=move || layout.preferences.with(|p|p.compact).to_string() on:click=move |_|layout.preferences.update(|p|p.compact = !p.compact)><Icon name="window"/></button>
                </div>
            </header>
            <div class="menubar">
                <div class="menus">{["File","Edit","View","Help"].into_iter().map(|m|view!{
                    <button class="flat" aria-expanded=move || (menu.get()==m).to_string() on:click=move |_|open_menu(m)>{m}</button>
                }).collect_view()}</div>
                <button class="command-key" on:click=move |_| {open_menu("Commands");}><Icon name="search"/>"Search, commands…"<kbd>"Ctrl K"</kbd></button>
            </div>
            <nav class="modulebar" aria-label="Modules">
                {MODULES.into_iter().map(|(name,icon)|view!{
                    <button class:active=move || route()==name aria-current=move || (route()==name).to_string()
                        disabled=move || !enabled(name) on:click=move |_|nav(name)><Icon name=icon/>{name}</button>
                }).collect_view()}
            </nav>
            <div class="module-host" hidden=move || route()!="Wiki">
                <ArticleEditor editor atlas chronology visible_articles/>
            </div>
            <div class="module-host" hidden=move || !matches!(route(),"Atlas"|"Vector")><AtlasPanel state=atlas/></div>
            <div class="module-host" hidden=move || !matches!(route(),"Timeline"|"Calendars")><ChronologyPanel state=chronology atlas/></div>
            <div class="module-host" hidden=move || route()!="Workspace"><WorkspaceScreen editor/></div>
            <div class="module-host" hidden=move || route()!="Settings"><SettingsScreen layout/></div>
            <div class="module-host" hidden=move || route()!="Onboarding"><TutorialControls editor atlas chronology/></div>
            <div id="operation-status" class="operation-status" role="status" aria-live="polite" hidden=move || !editor.busy.get() && editor.message.with(String::is_empty)>
                {move || if editor.busy.get() {"Working…".into()} else {editor.message.get()}}
                <button class="flat icon" aria-label="Dismiss message" disabled=move||editor.busy.get() on:click=move |_|editor.message.set(String::new())><Icon name="x"/></button>
            </div>
            <footer class="statusbar">
                <button class="flat path-status" disabled=move || editor.locked() on:click=move |_|nav("Workspace")><Icon name="folder"/><span>{move || editor.workspace.with(|w|w.path.clone())}</span></button>
                <span class="status-separator"></span><span class="save-status"><i class:pending=move || editor.locked()></i>
                    {move || if editor.busy.get() {"Working…"} else if editor.locked() {"Unsaved or pending"} else {"Local"}}</span>
                <div class="spacer"></div><span>{route}</span><span class="status-separator"></span>
                <button class="flat icon" aria-label="Concentration mode" on:click=move |_|layout.concentration()><Icon name="focus"/></button>
            </footer>
            </div>
            <Show when=move || !menu.with(|m|m.is_empty())>
                <div class="scrim production-command" on:click=move |_|menu.set("")>
                    <section class="dialog" on:keydown=cycle_menu role="dialog" aria-modal="true" aria-label=move || menu.get()
                        on:click=move |e|e.stop_propagation()>
                        <header><h2>{move || menu.get()}</h2><button node_ref=dismiss class="flat icon" aria-label="Close menu" on:click=close_menu><Icon name="x"/></button></header>
                        <Show when=move || menu.get()=="Commands">
                            <div class="search-box"><Icon name="search"/><input node_ref=command_input aria-label="Search commands" placeholder="Search commands or modules" prop:value=move || query.get()
                                on:input=move |e|query.set(event_target_value(&e))
                                on:keydown=move |e:web_sys::KeyboardEvent| if e.key()=="Enter"{
                                    if let Some(button)=web_sys::window().and_then(|w|w.document()).and_then(|d|d.query_selector(".command-list button:not([hidden]):not(:disabled)").ok().flatten()).and_then(|n|n.dyn_into::<web_sys::HtmlElement>().ok()) { button.click(); }
                                }/></div>
                        </Show>
                        <div class="command-list">
                            {MODULES.into_iter().map(|(name,icon)|view!{
                                <button hidden=move || match menu.get() {
                                    "Commands"=>!name.to_lowercase().contains(&query.get().to_lowercase()),
                                    "File"=>!matches!(name,"Workspace"|"Wiki"),
                                    "Edit"=>!matches!(name,"Wiki"|"Vector"|"Timeline"),
                                    "Help"=>name!="Onboarding",
                                    _=>false
                                } disabled=move || !enabled(name) on:click=move |ev| {close_menu(ev);nav(name);}><Icon name=icon/>{format!("Open {name}")}<div class="spacer"></div><Icon name="arrow"/></button>
                            }).collect_view()}
                            <button hidden=move || !matches!(menu.get(),"File"|"Commands") || (menu.get()=="Commands" && !"save article".contains(&query.get().to_lowercase()))
                                disabled=move||route()!="Wiki"||editor.busy.get()||editor.draft.with(|d|!d.dirty()||d.id.is_empty()) on:click=move |ev|{close_menu(ev);editor.save();}><Icon name="save"/>"Save article"</button>
                            <button hidden=move || !matches!(menu.get(),"File"|"Commands") || (menu.get()=="Commands" && !"new manuscript".contains(&query.get().to_lowercase()))
                                disabled=move||editor.locked() on:click=move |ev|{close_menu(ev);nav("Wiki");editor.reset_draft();}><Icon name="plus"/>"New manuscript"</button>
                            <button hidden=move||menu.get()!="Edit" disabled=move||route()!="Wiki"||editor.locked()||editor.back.with(Vec::is_empty) on:click=move |ev|{close_menu(ev);editor.navigate(true);}><Icon name="undo"/>"Back"</button>
                            <button hidden=move||menu.get()!="Edit" disabled=move||route()!="Wiki"||editor.locked()||editor.forward.with(Vec::is_empty) on:click=move |ev|{close_menu(ev);editor.navigate(false);}><Icon name="redo"/>"Forward"</button>
                            <button hidden=move || !matches!(menu.get(),"View"|"Commands") || (menu.get()=="Commands" && !"toggle concentration".contains(&query.get().to_lowercase())) on:click=move |ev|{close_menu(ev);layout.concentration();}><Icon name="focus"/>"Toggle concentration"</button>
                            <p class="no-commands" role="status">"No matching commands"</p>
                        </div>
                    </section>
                </div>
            </Show>
        </div>
    }
}

#[component]
fn WikiExplorer(editor: Editor, visible_articles: Memo<Vec<String>>) -> impl IntoView {
    view! {
        <div class="section stack">
                <form on:submit=move |event| {
                    event.prevent_default();
                    editor.run(async move {
                        editor.search_articles().await?;
                        Ok(String::new())
                    });
                }>
                    <label for="article-search">"Search articles"</label>
                    <input id="article-search" prop:value=move || editor.search.get()
                        disabled=move || editor.busy.get()
                        on:input=move |event| editor.search.set(event_target_value(&event))/>
                    <button disabled=move || editor.busy.get()>"Search"</button>
                </form>
                <button class="primary new" disabled=move || editor.locked()
                    on:click=move |_| editor.reset_draft()>"New article"</button>
                <span class="eyebrow">"Articles"</span>
                <nav class="tree" aria-label="Articles">
                    <For each=move || visible_articles.get() key=|id| id.clone() children=move |id| {
                        let key = id.clone();
                        let selected = id.clone();
                        let checked = id.clone();
                        let toggle = id.clone();
                        let checkbox_label = format!("Select {id} for bulk edit");
                        let title_id = id.clone();
                        view! {
                            <div class="metadata-article-row">
                                <input type="checkbox" aria-label=checkbox_label
                                    disabled=move || editor.locked()
                                    prop:checked=move || editor.selected.with(|s| s.contains(&checked))
                                    on:change=move |event| editor.selected.update(|s| {if event_target_checked(&event) {s.insert(toggle.clone());} else {s.remove(&toggle);}})/>
                                <button class:active=move || editor.draft.with(|draft| draft.id == selected)
                                    disabled=move || editor.locked()
                                    on:click=move |_| editor.open(key.clone())><Icon name="file"/>{move || editor.catalog.with(|catalog|catalog.iter().find(|a|a.id==title_id).map(|a|a.title.clone()).unwrap_or_else(||title_id.clone()))}</button>
                            </div>
                        }
                    }/>
                </nav>
                <MetadataBrowser editor visible=visible_articles/>
        </div>
    }
}

fn choose_folder(editor: Editor) {
    if editor.locked() {
        return;
    }
    editor.run(async move {
        if let Some(info) = editor
            .empty::<Option<WorkspaceInfo>>("choose_workspace")
            .await?
        {
            editor.set_workspace(info);
            editor.list().await?;
        }
        Ok(String::new())
    });
}

#[component]
fn WorkspaceScreen(editor: Editor) -> impl IntoView {
    let name = move || {
        editor.workspace.with(|w| {
            if w.is_sample {
                "Sere Basin".to_owned()
            } else {
                w.path
                    .rsplit(['/', '\\'])
                    .find(|p| !p.is_empty())
                    .unwrap_or("Local")
                    .to_owned()
            }
        })
    };
    view! {
        <Frame left_title="Archive" right_title="Workspace details"
            left=Box::new(move ||view!{
                <div class="section stack"><span class="eyebrow">"Workspaces"</span>
                    <button class="primary" disabled=move||editor.locked() on:click=move |_|choose_folder(editor)><Icon name="folder"/>"Open folder"</button>
                    <div class="tree"><div class="row"><Icon name="folder"/>"Current workspace"</div>
                    <button on:click=move |_|editor.auxiliary.set("Onboarding") disabled=move||editor.locked()><Icon name="book"/>"Practice world"</button></div>
                </div>
                <div class="section stack"><span class="eyebrow">"Storage"</span><div class="row"><Icon name="shield"/>"Offline-first"</div><p class="hint">"Your world lives in portable local files."</p></div>
            }.into_any())
            right=Box::new(move ||view!{
                <div class="section stack"><span class="eyebrow">"Active workspace"</span>
                <div class="feature-seal"><Icon name="folder"/></div><h2>{name}</h2>
                <p class="hint">{move||if editor.workspace.with(|w|w.is_sample){"Practice workspace"}else{"Local workspace"}}</p>
                <span>"Directory"</span><p class="path-field">{move ||editor.workspace.with(|w|w.path.clone())}</p>
                <span>"Contents"</span><p class="hint">{move||format!("{} articles",editor.articles.with(Vec::len))}</p>
                </div>
                <div class="section stack"><span class="eyebrow">"Local operations"</span><WorkspaceControls editor/></div>
            }.into_any())>
            <div class="module-toolbar"><span class="crumb">"Workspace / "<b>"Local archive"</b></span><div class="spacer"></div><button class="primary" disabled=move||editor.locked() on:click=move |_|choose_folder(editor)><Icon name="folder"/>"Open local folder"</button></div>
            <div class="stage archive-stage"><div class="archive-content">
                <div class="archive-head"><div class="eyebrow">"World archive"</div><h1>"Your workspaces"</h1><p>"Open the local directory containing your world."</p></div>
                <div class="folder-grid">
                    <div class="workspace-folder active-folder"><div class="folder-object sage"><i></i><div class="folder-paper"></div><div class="folder-front"><Icon name="folder"/></div></div><div class="folder-info"><h2>{name}</h2><small>{move||format!("{} articles",editor.articles.with(Vec::len))}</small><p class="folder-path">{move ||editor.workspace.with(|w|w.path.clone())}</p></div><span class="badge green">"Open"</span></div>
                    <button class="workspace-folder" disabled=move||editor.locked()||editor.workspace.with(|w|w.is_sample) on:click=move |_|tutorials::open_sample(editor,false)><div class="folder-object"><i></i><div class="folder-paper"></div><div class="folder-front"><Icon name="book"/></div></div><div class="folder-info"><h2>"Sere Basin"</h2><small>"Practice workspace"</small></div></button>
                    <button class="workspace-folder" disabled=move||editor.locked()||editor.workspace.with(|w|w.is_default) on:click=move |_|editor.run(async move{editor.set_workspace(editor.empty("default_workspace").await?);editor.list().await?;Ok("Opened the default workspace.".into())})><div class="folder-object sand"><i></i><div class="folder-paper"></div><div class="folder-front"><Icon name="folder"/></div></div><div class="folder-info"><h2>"Default workspace"</h2><small>"App-managed folder"</small></div></button>
                </div>
                <div class="archive-rule"></div><div class="archive-actions"><div><h2>"Practice with Sere Basin"</h2><p class="hint">"A sample world separate from your own lore."</p></div><button disabled=move||editor.locked() on:click=move |_|editor.auxiliary.set("Onboarding")><Icon name="arrow"/>"Open walkthrough"</button></div>
            </div></div>
        </Frame>
    }
}

#[component]
fn SettingsScreen(layout: Layout) -> impl IntoView {
    let page = RwSignal::new("Appearance");
    let sample = RwSignal::new(false);
    view! {
        <Frame left_title="Preferences" right_title="Design preview"
            left=Box::new(move ||view!{<div class="tree">{[("Appearance","layers"),("Workspace","folder"),("Accessibility","eye"),("About","info")].into_iter().map(|(label,icon)|view!{<button class:active=move||page.get()==label on:click=move |_|page.set(label)><Icon name=icon/>{label}</button>}).collect_view()}</div>}.into_any())
            right=Box::new(move ||view!{
                <div class="section"><span class="eyebrow">"Material sample"</span>
                    <div class="sample-material material-raised"><span>"Raised controls"</span>
                        <button aria-pressed=move||sample.get().to_string() on:click=move|_|sample.update(|v|*v = !*v)><Icon name="check"/>"Example"</button>
                    </div>
                    <div class="sample-material material-recessed"><span>"Recessed field"</span><input value="Manuscript" aria-label="Example field"/></div>
                    <div class="sample-material paper"><span class="editor-font">"Paper & editorial type"</span><p class="hint">"A quieter writing surface."</p></div>
                </div>
                <div class="section stack"><span class="eyebrow">"Native materials"</span>
                    <p class="hint">"Mica and Liquid Glass depend on system support. Choose Opaque surfaces in Accessibility to turn both off."</p>
                </div>
            }.into_any())>
            <div class="module-toolbar"><span class="crumb">"Settings / "<b>{move ||page.get()}</b></span><div class="spacer"></div><button on:click=move |_|layout.reset()><Icon name="rotate"/>"Reset preferences"</button></div>
            <div class="stage settings-stage"><div class="settings-sheet"><div class="archive-head"><div class="eyebrow">"Preferences"</div><h1>{move||page.get()}</h1><p>"Personalize your desktop environment."</p></div>
                <div class="preference-list">
                    <div hidden=move||page.get()!="Appearance">
                        <div class="preference-row"><div><h3>"Surface palette"</h3><p>"Lavender workspace, ivory paper and sage auxiliary panels."</p></div><div class="palette-mini">{["#F2EBF3","#FCFAF7","#E8DFEB","#7D5BA6","#DEE7DF","#829B89","#486454"].into_iter().map(|c|view!{<span title=c style=format!("background:{c}")></span>}).collect_view()}</div></div>
                        <div class="preference-row"><div><h3>"Reading typeface"</h3><p>"Local editorial font."</p></div><select aria-label="Reading typeface" prop:value=move||layout.preferences.with(|p|p.paper.clone()) on:change=move|e|layout.preferences.update(|p|p.paper=event_target_value(&e))><option>"Georgia"</option><option>"Times New Roman"</option></select></div>
                        <div class="preference-row"><div><h3>"Interface density"</h3><p>"Compact desktop controls."</p></div><crate::presentation::kit::Switch label="Compact window" checked=Signal::derive(move||layout.preferences.with(|p|p.compact)) change=Callback::new(move|v|layout.preferences.update(|p|p.compact=v))/></div>
                    </div>
                    <div hidden=move||page.get()!="Workspace"><div class="preference-row"><div><h3>"Remember panel layout"</h3><p>"Store presentation preferences for this workspace."</p></div><crate::presentation::kit::Switch label="Enabled" checked=Signal::derive(move||layout.preferences.with(|p|p.remember)) change=Callback::new(move|v|layout.preferences.update(|p|p.remember=v))/></div></div>
                    <div hidden=move||page.get()!="Accessibility">
                        <div class="preference-row"><div><h3>"Opaque surfaces"</h3><p>"Turn off Mica and floating glass effects."</p></div><crate::presentation::kit::Switch label="Opaque surfaces" checked=Signal::derive(move||layout.preferences.with(|p|p.opaque)) change=Callback::new(move|v|layout.preferences.update(|p|p.opaque=v))/></div>
                        <div class="preference-row"><div><h3>"Reduce motion"</h3><p>"Disable entrance animations and transitions."</p></div><crate::presentation::kit::Switch label="Enabled" checked=Signal::derive(move||layout.preferences.with(|p|p.motion)) change=Callback::new(move|v|layout.preferences.update(|p|p.motion=v))/></div></div>
                    <div hidden=move||page.get()!="About"><div class="preference-row"><h3>"Loreforge"</h3><span class="badge green">"Offline"</span></div></div>
                </div>
            </div></div>
        </Frame>
    }
}

#[component]
fn WorkspaceControls(editor: Editor) -> impl IntoView {
    let commit_message = RwSignal::new(String::new());
    Effect::new(move |_| {
        editor.workspace.with(|_| ());
        commit_message.set(String::new());
    });
    let has_target = move || editor.workspace.with(|info| info.git.is_some());
    view! {
        <div class="workspace">
            <p class="path">{move || editor.workspace.with(|info| info.path.clone())}</p>
            <div class="controls">
                <button disabled=move || editor.locked() on:click=move |_| editor.run(async move {
                    let selected = editor.empty::<Option<WorkspaceInfo>>("choose_workspace").await?;
                    if let Some(info) = selected {
                        editor.set_workspace(info);
                        commit_message.set(String::new());
                        editor.list().await?;
                    }
                    Ok(String::new())
                })>"Choose workspace"</button>
                <button disabled=move || editor.locked() || editor.workspace.with(|info| info.is_default)
                    on:click=move |_| editor.run(async move {
                        editor.set_workspace(editor.empty("default_workspace").await?);
                        commit_message.set(String::new());
                        editor.list().await?;
                        Ok("Opened the default workspace.".into())
                    })>"Default workspace"</button>
                <button disabled=move || editor.locked() on:click=move |_| editor.run(async move {
                    editor.set_workspace(editor.empty("refresh").await?);
                    editor.list().await?;
                    Ok("Refreshed from disk.".into())
                })>"Refresh disk"</button>
                <Show when=move || editor.workspace.with(|info| info.is_sample)>
                    <span class="sample-label">"Sample · Sere Basin"</span>
                    <button disabled=move || editor.locked() on:click=move |_| editor.run(async move {
                        editor.set_workspace(editor.empty("leave_sample").await?);
                        editor.list().await?;
                        Ok("Returned to your workspace.".into())
                    })>"Return to my workspace"</button>
                </Show>
            </div>
            <Show when=move || editor.workspace.with(|info| info.is_git)>
                <form class="controls" on:submit=move |event| {
                    event.prevent_default();
                    editor.run(async move {
                        let command = if editor.atlas_active.get_untracked() { "commit_atlas" } else if editor.chronology_active.get_untracked() { "commit_chronology" } else { "commit_articles" };
                        let outcome: Outcome = editor.call(command, CommitMessage {
                            message: commit_message.get_untracked(),
                        }).await?;
                        commit_message.set(String::new());
                        editor.private_confirmed.set(false);
                        editor.history.set(None);
                        Ok(outcome.index_warning.unwrap_or(outcome.message))
                    });
                }>
                    <input aria-label="Commit message" placeholder="Commit message"
                        prop:value=move || commit_message.get()
                        disabled=move || editor.locked()
                        on:input=move |event| commit_message.set(event_target_value(&event))/>
                    <button disabled=move || editor.locked() || commit_message.with(|msg| msg.trim().is_empty())>
                        {move || if editor.atlas_active.get() { "Commit atlas changes" } else if editor.chronology_active.get() { "Commit chronology changes" } else { "Commit article changes" }}
                    </button>
                </form>
            </Show>
            <Show when=has_target fallback=move || view! {
                <small>{move || editor.workspace.with(|info| info.git_note.clone())}</small>
            }>
                <div class="controls sync">
                    <span>{move || editor.workspace.with(|info| info.git.as_ref()
                        .map(|target| format!("{} · {}", target.repository, target.branch)))}</span>
                    <button disabled=move || editor.locked() on:click=move |_| editor.sync("pull")>"Pull"</button>
                    <label>
                        <input type="checkbox" prop:checked=move || editor.private_confirmed.get()
                            disabled=move || editor.busy.get()
                            on:change=move |event| editor.private_confirmed.set(event_target_checked(&event))/>
                        "I verified this repository is private"
                    </label>
                    <button disabled=move || editor.locked() || !editor.private_confirmed.get()
                        on:click=move |_| editor.sync("push")>"Push"</button>
                </div>
            </Show>
        </div>
    }
}

// The DOM selection is in UTF-16 code units; Rust strings use UTF-8 bytes.
fn utf16_byte(value: &str, cursor: usize) -> usize {
    let mut units = 0;
    for (index, c) in value.char_indices() {
        if units >= cursor || units + c.len_utf16() > cursor {
            return index;
        }
        units += c.len_utf16();
    }
    value.len()
}

#[component]
fn ArticleEditor(
    editor: Editor,
    atlas: AtlasState,
    chronology: ChronologyState,
    visible_articles: Memo<Vec<String>>,
) -> impl IntoView {
    let lookup = editor.catalog;
    let preview = Memo::new(move |_| {
        lookup.with(|lookup| {
            editor
                .draft
                .with(|draft| markdown::render_with_resolver(&draft.body, &lookup.resolver()).html)
        })
    });
    let mentions = Memo::new(move |_| {
        lookup.with(|lookup| {
            editor.draft.with(|draft| {
                links::mentions_with_resolver(
                    &markdown::prose(&draft.body),
                    &draft.id,
                    &lookup.resolver(),
                )
            })
        })
    });
    let rename_to = RwSignal::new(String::new());
    let textarea = NodeRef::<leptos::html::Textarea>::new();
    let completion = RwSignal::new(None::<(usize, usize, String)>);
    let selection = Memo::new(move |_| {
        (
            editor.draft.with(|d| d.id.clone()),
            editor.workspace.with(|w| w.generation),
        )
    });
    Effect::new(move |_| {
        selection.get();
        completion.set(None);
        rename_to.set(String::new());
    });
    let update_completion = move || {
        let Some(node) = textarea.get_untracked() else {
            return;
        };
        let value = node.value();
        let cursor = node.selection_start().ok().flatten().unwrap_or_default() as usize;
        let end = utf16_byte(&value, cursor);
        completion.set(markdown::completion_range(&value, end));
    };
    let suggestions = Memo::new(move |_| {
        completion.with(|current| {
            current
                .as_ref()
                .map(|(_, _, query)| {
                    editor
                        .catalog
                        .with(|catalog| catalog.suggestions(query).cloned().collect::<Vec<_>>())
                })
                .unwrap_or_default()
        })
    });
    view! {
            <Frame left_title="Manuscripts" right_title="Article inspector"
                left=Box::new(move ||view!{<WikiExplorer editor visible_articles/>}.into_any())
                right=Box::new(move ||view!{<div class="section stack">            <label for="article-slug">"Article slug"</label>
                <input id="article-slug" placeholder="article-slug"
                    prop:value=move || editor.draft.with(|draft| draft.id.clone())
                    disabled=move || editor.busy.get() || editor.draft.with(|draft| draft.expected.is_some())
                    on:input=move |event| editor.draft.update(|draft| draft.id = event_target_value(&event))/>
                <Show when=move || editor.draft.with(|draft| draft.expected.is_some())>
                    <details class="metadata-controls"><summary>"Rename / move article"</summary>
                    <form class="controls" on:submit=move |event| {
                        event.prevent_default();
                        editor.rename(rename_to.get_untracked());
                        rename_to.set(String::new());
                    }>
                        <input aria-label="New article slug" placeholder="New slug" prop:value=move || rename_to.get()
                            disabled=move || editor.locked() on:input=move |event| rename_to.set(event_target_value(&event))/>
                        <button disabled=move || editor.locked() || !rename_to.with(|s| loreforge_core::valid_id(s))>"Rename / move article"</button>
                    </form></details>
                </Show>
    <MetadataPanel editor atlas/>            <Show when=move || !editor.backlinks.with(Vec::is_empty)>
                    <h2>"Backlinks"</h2>
                    <div class="controls">
                        <For each=move || editor.backlinks.get() key=|id| id.clone() children=move |id| {
                            let key = id.clone();
                            view! { <button disabled=move || editor.locked() on:click=move |_| editor.open(key.clone())>{id}</button> }
                        }/>
                    </div>
                </Show>
                <Show when=move || !mentions.with(|items| items.is_empty())>
                    <h2>"Unlinked mentions"</h2>
                    <p class="hint">"Existing articles mentioned in the current draft outside explicit links."</p>
                    <div class="controls">
                        <For each=move || mentions.get() key=|id| id.clone()
                            children=move |id| {
                                let target = id.clone();
                                view! { <button disabled=move || editor.locked() on:click=move |_| editor.open(target.clone())>{id}</button> }
                            }/>
                    </div>
                </Show>
                <ArticleMapLinks atlas stable=Signal::derive(move || editor.draft.with(|draft| {
                    draft.expected.as_deref().and_then(loreforge_core::atlas::article_id).map(str::to_owned)
                }))/>
                <ArticleEvents state=chronology stable=Signal::derive(move || editor.draft.with(|draft| {
                    draft.expected.as_deref().and_then(loreforge_core::atlas::article_id).map(str::to_owned)
                }))/>
                <History editor/>
    </div>}.into_any())>
            <div class="module-toolbar">
                <span class="crumb">"Wiki / "<b>{move ||editor.draft.with(|d|if d.id.is_empty(){"New article".into()}else{editor.catalog.with(|c|c.iter().find(|a|a.id==d.id).map(|a|a.title.clone()).unwrap_or_else(||d.id.clone()))})}</b></span>
                <div class="controls manuscript-navigation">
                    <button disabled=move || editor.locked() || editor.back.with(Vec::is_empty)
                        on:click=move |_| editor.navigate(true)>"Back"</button>
                    <button disabled=move || editor.locked() || editor.forward.with(Vec::is_empty)
                        on:click=move |_| editor.navigate(false)>"Forward"</button>
                </div>
                <div class="spacer"></div>
                <div class="segmented"><button class:active=move || !editor.reading_edit.get() on:click=move |_|editor.reading_edit.set(false)><Icon name="book"/>"Read"</button><button class:active=move || editor.reading_edit.get() on:click=move |_|editor.reading_edit.set(true)><Icon name="edit"/>"Edit"</button></div>
                <button class="primary" disabled=move || editor.busy.get() || editor.draft.with(|draft| !draft.dirty() || draft.id.is_empty()) on:click=move |_|editor.save()><Icon name="save"/>"Save"</button>
            </div>
            <div class="tabs" aria-label="Open manuscripts">
                <For each=move || {
                    let current=editor.draft.with(|d|d.id.clone());
                    let mut history=editor.back.get();
                    history.extend(editor.forward.get());
                    let mut all=editor.catalog.with(|catalog| {
                        let resolver=catalog.resolver();
                        history.iter().filter_map(|target|match resolver.resolve(target) {
                            Resolution::Found(article)=>Some(article.id.clone()),
                            _=>None
                        }).collect::<Vec<_>>()
                    });
                    all.push(current.clone());
                    let mut seen=BTreeSet::new();
                    all.retain(|id| !id.is_empty() && seen.insert(id.clone()));
                    let mut tabs=all.into_iter().rev().take(12).rev().collect::<Vec<_>>();
                    if !current.is_empty() && !tabs.contains(&current) {
                        if tabs.len()==12 { tabs.remove(0); }
                        tabs.push(current);
                    }
                    tabs
                } key=|id|id.clone() children=move |id| {
                    let active=id.clone();let target=id.clone();
                    view!{
                        <button class="tab" class:active=move||editor.draft.with(|d|d.id==active)
                            disabled=move||editor.locked()
                            on:click=move |_|editor.open(target.clone())><Icon name="file"/>{move||editor.catalog.with(|c|c.iter().find(|a|a.id==id).map(|a|a.title.clone()).unwrap_or_else(||id.clone()))}</button>
                    }
                }/>
                <button class="flat icon" aria-label="New manuscript tab" disabled=move||editor.locked() on:click=move |_|editor.reset_draft()><Icon name="plus"/></button>
            </div>
            <div class="stage wiki-stage">
            <Show when=move || !editor.reading_edit.get() && editor.draft.with(|d|d.id.is_empty() && d.body.is_empty())>
                <div class="state-view"><div class="state-card">
                    <div class="state-icon"><Icon name="book"/></div>
                    <h2>{move||if editor.busy.get(){"Loading workspace…"}else if editor.workspace.with(|w|w.generation==0){"Unable to open workspace"}else{"No manuscript selected"}}</h2>
                    <p>{move||if editor.workspace.with(|w|w.generation==0)&&!editor.busy.get(){editor.message.get()}else{"Choose an article or start a new manuscript.".into()}}</p>
                    <Show when=move||!editor.busy.get()>
                        <button class="primary" on:click=move |_|if editor.workspace.with_untracked(|w|w.generation==0){initialize_workspace(editor)}else{editor.reset_draft()}>
                            {move||if editor.workspace.with(|w|w.generation==0){"Retry"}else{"New article"}}
                        </button>
                    </Show>
                </div></div>
            </Show>
            <section class="editor paper manuscript" aria-label="Article editor" hidden=move||!editor.reading_edit.get()&&editor.draft.with(|d|d.id.is_empty()&&d.body.is_empty())><div class="manuscript-inner">
                <div class="bookmark-ribbon" aria-hidden="true"></div>
                <div class="article-kicker"><Icon name="book"/>"Manuscript"<span>"/"</span>{move||editor.draft.with(|d|d.id.replace('-', " "))}</div>
                <div class="panes">
                    <div hidden=move || !editor.reading_edit.get()>
                        <label for="article-body">"Markdown"</label>
                        <textarea id="article-body" node_ref=textarea placeholder="# Article title"
                            prop:value=move || editor.draft.with(|draft| draft.body.clone())
                            disabled=move || editor.busy.get()
                            on:input=move |event| {
                                editor.draft.update(|draft| draft.body = event_target_value(&event));
                                update_completion();
                            }
                            on:click=move |_| update_completion()
                            on:keyup=move |event: web_sys::KeyboardEvent| {
                                if event.key() == "Escape" { completion.set(None); }
                                else { update_completion(); }
                            }/>
                        <Show when=move || !suggestions.with(Vec::is_empty) && !editor.busy.get()>
                            <div class="wiki-suggestions" aria-label="Article autocomplete">
                                <For each=move || suggestions.get() key=|a| (a.id.clone(),a.title.clone(),a.stable.clone()) children=move |article| {
                                    let label = format!("{} ({})", article.title, article.id);
                                    view! {
                                        <button type="button" on:click=move |_| {
                                            let Some(node) = textarea.get_untracked() else { return };
                                            let mut body = node.value();
                                            let cursor = node.selection_start().ok().flatten().unwrap_or_default() as usize;
                                            let Some((start, end, _)) = markdown::completion_range(&body, utf16_byte(&body, cursor)) else { return };
                                            let title = if links::valid_target(&article.title) { &article.title } else { &article.id };
                                            let label=body[start..end].strip_suffix("]]").and_then(|t|t.split_once('|')).map_or(title.as_str(),|(_,label)|label);
                                            let reference = format!("[[{}|{}]]", article.reference(), label);
                                            body.replace_range(start..end, &reference);
                                            let caret = body[..start + reference.len()].encode_utf16().count() as u32;
                                            editor.draft.update(|draft| draft.body = body.clone());
                                            node.set_value(&body);
                                            let _ = node.focus();
                                            let _ = node.set_selection_range(caret, caret);
                                            completion.set(None);
                                        }>{label}</button>
                                    }
                                }/>
                            </div>
                        </Show>
                    </div>
                    <div>
                        <div class="preview article-content" inner_html=move || preview.get() on:click=move |event: web_sys::MouseEvent| {
                            let href = event.target()
                                .and_then(|target| target.dyn_into::<Element>().ok())
                                .and_then(|element| element.closest("a").ok().flatten())
                                .and_then(|anchor| anchor.get_attribute("href"));
                            if let Some(target) = href.as_deref().and_then(markdown::target_from_href) {
                                event.prevent_default();
                                editor.follow(target);
                            }
                        }/>
                    </div>
                </div>
                <div class="controls" hidden=move||!editor.reading_edit.get()&&!editor.draft.with(Draft::dirty)>
                    <button disabled=move || editor.busy.get() || !editor.draft.with(|d| d.dirty() && d.expected.is_some())
                        on:click=move |_| {
                            editor.draft.update(|draft| {
                                draft.id.clear();
                                draft.body = links::without_aliases(&loreforge_core::atlas::without_article_id(&draft.body));
                                draft.expected = None;
                            });
                            editor.history.set(None);
                            editor.backlinks.set(Vec::new());
                            editor.message.set("Enter a new slug and save. The original article stays on disk.".into());
                        }>"Keep as new draft"</button>
                    <button disabled=move || editor.busy.get() || !editor.draft.with(Draft::dirty) on:click=move |_| {
                        editor.draft.update(|draft| {
                            if let Some(expected) = &draft.expected {
                                draft.body.clone_from(expected);
                            } else {
                                *draft = Draft::default();
                            }
                        });
                    }>"Discard edits"</button>
                </div>
            </div></section></div>
            </Frame>
        }
}

#[component]
fn History(editor: Editor) -> impl IntoView {
    view! {
        <Show when=move || editor.workspace.with(|info| info.is_git) && editor.draft.with(|draft| draft.expected.is_some())>
            <button disabled=move || editor.locked() on:click=move |_| editor.run(async move {
                let id = editor.draft.with_untracked(|draft| draft.id.clone());
                editor.history.set(Some(editor.call("history", Id { id: &id }).await?));
                Ok(String::new())
            })>"Show revisions"</button>
            <p>{move || editor.history.with(|history| history.as_ref().filter(|items| items.is_empty())
                .map(|_| "No committed revisions for this article yet."))}</p>
            <ul class="revisions">
                <For each=move || editor.history.get().unwrap_or_default() key=|entry| entry.commit.clone()
                    children=move |entry| {
                        let commit = entry.commit;
                        view! {
                            <li>
                                <span>{format!("{} · {} · {}", &commit[..7], entry.date, entry.subject)}</span>
                                {if entry.contains_article {
                                    view! { <button disabled=move || editor.locked() on:click=move |_| {
                                        let commit = commit.clone();
                                        editor.run(async move {
                                            let id = editor.draft.with_untracked(|draft| draft.id.clone());
                                            let article: Article = editor.call("revision", RevisionRequest { id: &id, commit: &commit }).await?;
                                            editor.draft.update(|draft| {
                                                use loreforge_core::atlas::{article_id, attach_article_id, without_article_id};
                                                draft.body = match draft.expected.as_deref().and_then(article_id) {
                                                    Some(id) if article_id(&article.body) != Some(id) => attach_article_id(&without_article_id(&article.body), id),
                                                    None if article_id(&article.body).is_some() => without_article_id(&article.body),
                                                    _ => article.body,
                                                };
                                            });
                                            Ok("Loaded revision into the editor. Save to write it to disk.".into())
                                        });
                                    }>"Load as draft"</button> }.into_any()
                                } else {
                                    view! { <span>"Deleted in this revision"</span> }.into_any()
                                }}
                            </li>
                        }
                    }/>
            </ul>
        </Show>
    }
}
