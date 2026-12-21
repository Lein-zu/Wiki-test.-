use std::{collections::BTreeSet, future::Future};

mod metadata_panel;
mod tutorials;
use metadata_panel::{MetadataBrowser, MetadataPanel};
use tutorials::TutorialControls;

use leptos::prelude::*;
use loreforge_core::{
    links::{self, ArticleSummary, Resolution},
    markdown, metadata, Article, GitTarget, Outcome, Revision, WorkspaceInfo,
};
use serde::{de::DeserializeOwned, Serialize};
use wasm_bindgen::{closure::Closure, JsCast};
use wasm_bindgen_futures::spawn_local;
use web_sys::Element;

use crate::{
    api,
    atlas_ui::{ArticleMapLinks, AtlasPanel, AtlasState},
    chronology_ui::{ArticleEvents, ChronologyPanel, ChronologyState},
    panels::{Divider, InspectorToggle, PanelOptions, Panels},
    workbench::{Appearance, AppearanceControls},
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
    article_mode: RwSignal<&'static str>,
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
    pub(crate) vector_pending: RwSignal<bool>,
    pub(crate) sketch_at_risk: RwSignal<bool>,
    pub(crate) atlas_epoch: RwSignal<u32>,
    private_confirmed: RwSignal<bool>,
}

impl Editor {
    fn new() -> Self {
        Self {
            draft: RwSignal::new(Draft::default()),
            article_mode: RwSignal::new("edit"),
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
            vector_pending: RwSignal::new(false),
            sketch_at_risk: RwSignal::new(false),
            atlas_epoch: RwSignal::new(0),
            private_confirmed: RwSignal::new(false),
        }
    }

    pub(crate) fn locked(self) -> bool {
        self.busy.get()
            || self.vector_pending.get()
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
        if self.article_mode.get_untracked() == "read" {
            self.article_mode.set("edit");
        }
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

#[derive(Clone, PartialEq, Eq)]
enum PaletteAction {
    Wiki,
    Atlas,
    Timeline,
    NewArticle,
    Appearance,
    Article(String),
    Map(String),
    Feature(loreforge_core::chronology::AtlasTarget),
    Event(String),
}

#[derive(Clone, PartialEq, Eq)]
struct PaletteEntry {
    label: String,
    detail: String,
    action: PaletteAction,
}

#[component]
pub fn App() -> impl IntoView {
    let editor = Editor::new();
    let chronology = ChronologyState::new(editor);
    let atlas = AtlasState::new(editor, chronology);
    let appearance = Appearance::new();
    let panels = Panels::new();
    let lens_ready = RwSignal::new(false);
    provide_context(appearance);
    provide_context(panels);
    let shell_node = NodeRef::<leptos::html::Div>::new();
    let width = RwSignal::new(
        window()
            .inner_width()
            .ok()
            .and_then(|value| value.as_f64())
            .unwrap_or(1366.0) as u32,
    );
    let nav_open =
        RwSignal::new(appearance.nav_open.get_untracked() && width.get_untracked() >= 800);
    let inspector_open =
        RwSignal::new(appearance.inspector_open.get_untracked() && width.get_untracked() >= 1080);
    let nav_override = RwSignal::new(false);
    let inspector_override = RwSignal::new(false);
    let resize = StoredValue::new_local(None::<(web_sys::ResizeObserver, Closure<dyn FnMut()>)>);
    Effect::new(move |_| {
        let Some(shell) = shell_node.get() else {
            return;
        };
        let callback = Closure::wrap(Box::new(move || {
            if let Some(shell) = shell_node.get_untracked() {
                let next = shell.client_width().max(0) as u32;
                if width.get_untracked() != next {
                    // Temporary panel reveals apply only to the current viewport.
                    nav_override.set(false);
                    inspector_override.set(false);
                    width.set(next);
                }
            }
        }) as Box<dyn FnMut()>);
        if let Ok(observer) = web_sys::ResizeObserver::new(callback.as_ref().unchecked_ref()) {
            observer.observe(&shell);
            resize.set_value(Some((observer, callback)));
        }
    });
    on_cleanup(move || {
        resize.with_value(|value| {
            if let Some((observer, _)) = value {
                observer.disconnect();
            }
        });
    });
    Effect::new(move |_| {
        let w = width.get();
        let wiki = !editor.atlas_active.get() && !editor.chronology_active.get();
        let available = w.saturating_sub(if w < 480 || !panels.rail.get() { 0 } else { 56 });
        let nav_width = appearance.nav.get();
        let nav = appearance.nav_open.get()
            && (nav_override.get() || (w >= 800 && available >= nav_width + 560));
        let occupied = if wiki && nav { nav_width } else { 0 };
        let reserve = if wiki { 560 } else { 640 };
        let fits = available >= occupied + appearance.inspector.get() + reserve;
        nav_open.set(nav);
        inspector_open.set(
            appearance.inspector_open.get() && (inspector_override.get() || (w >= 1080 && fits)),
        );
    });
    let focus = RwSignal::new(false);
    let vector_launch = RwSignal::new(false);
    let vector_section = Memo::new(move |_| atlas.vector_section(vector_launch.get()));
    let flyout = RwSignal::new("");
    let query = RwSignal::new(String::new());
    let palette_keyboard = RwSignal::new(false);
    let palette_input = NodeRef::<leptos::html::Input>::new();
    let palette_trigger = NodeRef::<leptos::html::Button>::new();
    let toolbar_trigger = NodeRef::<leptos::html::Button>::new();
    let palette_close = NodeRef::<leptos::html::Button>::new();
    let workspace_trigger = NodeRef::<leptos::html::Button>::new();
    let new_trigger = NodeRef::<leptos::html::Button>::new();
    let appearance_trigger = NodeRef::<leptos::html::Button>::new();
    let panels_trigger = NodeRef::<leptos::html::Button>::new();
    let origin = StoredValue::new_local(None::<web_sys::HtmlElement>);
    // Keep the mounted editors and their selections, but exclude the background
    // from focus and accessibility navigation while the command dialog is open.
    let isolate = move |modal: bool| {
        if let Some(shell) = shell_node.get_untracked() {
            for selector in [".lf-chrome", ".tutorials", ".lf-workbench", ".status"] {
                if let Ok(Some(node)) = shell.query_selector(selector) {
                    let _ = node.toggle_attribute_with_force("inert", modal);
                }
            }
        }
    };
    let open_palette = move || {
        if flyout.get_untracked() == "palette" {
            return;
        }
        // Native top-layer popovers otherwise paint over the modal palette.
        if let Ok(Some(popover)) = document().query_selector(".lf-quick:popover-open") {
            let selector = format!("[popovertarget='{}']", popover.id());
            if let Ok(Some(target)) = document().query_selector(&selector) {
                if let Ok(button) = target.dyn_into::<web_sys::HtmlElement>() {
                    button.click();
                }
            }
        }
        origin.set_value(
            document()
                .active_element()
                .and_then(|node| node.dyn_into::<web_sys::HtmlElement>().ok()),
        );
        isolate(true);
        query.set(String::new());
        flyout.set("palette");
    };
    let toggle_toolbar = move || {
        if flyout.get_untracked() != "palette" {
            flyout.set("");
            if focus.get_untracked() {
                focus.set(false);
                appearance.toolbar_open.set(true);
                return;
            }
            let collapsing = appearance.toolbar_open.get_untracked();
            let will_hide_focus = collapsing
                && document().active_element().is_some_and(|node| {
                    node.closest(".lf-menu, .lf-aux-toolbar, .lf-document-tab, .lf-vector-tools")
                        .ok()
                        .flatten()
                        .is_some()
                });
            appearance.toolbar_open.set(!collapsing);
            if will_hide_focus {
                if let Some(node) = toolbar_trigger.get_untracked() {
                    let _ = node.focus();
                }
            }
        }
    };
    let toggle_nav = move || {
        if editor.atlas_active.get_untracked() || editor.chronology_active.get_untracked() {
            return;
        }
        let open = focus.get_untracked() || !nav_open.get_untracked();
        focus.set(false);
        nav_override.set(open);
        appearance.nav_open.set(open);
    };
    let toggle_inspector = move || {
        let open = focus.get_untracked() || !inspector_open.get_untracked();
        focus.set(false);
        inspector_override.set(open);
        appearance.inspector_open.set(open);
    };
    provide_context(InspectorToggle(Callback::new(move |()| toggle_inspector())));
    let toggle_focus = move || {
        flyout.set("");
        focus.update(|value| *value = !*value);
    };
    let shortcut = window_event_listener(leptos::ev::keydown, move |event| {
        if (event.ctrl_key() || event.meta_key())
            && event.shift_key()
            && !event.alt_key()
            && !event.is_composing()
            && !event.default_prevented()
            && flyout.get_untracked() != "palette"
        {
            let command = match event.code().as_str() {
                "Digit1" => Some(1),
                "Digit2" => Some(2),
                "Digit3" => Some(3),
                "Digit4" => Some(4),
                "Digit5" => Some(5),
                "Digit6" => Some(6),
                _ => None,
            };
            if let Some(command) = command {
                event.prevent_default();
                if !event.repeat() {
                    match command {
                        1 => toggle_toolbar(),
                        2 => toggle_nav(),
                        3 => toggle_inspector(),
                        4 => toggle_focus(),
                        5 => panels.rail.update(|v| *v = !*v),
                        _ => panels.context.update(|v| *v = !*v),
                    }
                }
                return;
            }
        }
        if (event.ctrl_key() || event.meta_key())
            && !event.alt_key()
            && !event.shift_key()
            && !event.is_composing()
            && !event.default_prevented()
            && event.key().eq_ignore_ascii_case("k")
        {
            event.prevent_default();
            if !event.repeat() {
                palette_keyboard.set(true);
                open_palette();
            }
        }
    });
    on_cleanup(move || shortcut.remove());
    let close_palette = move || {
        let modal = flyout.get_untracked() == "palette";
        let trigger = match flyout.get_untracked() {
            "panels" => panels_trigger,
            "workspace" => workspace_trigger,
            "new" => new_trigger,
            "appearance" => appearance_trigger,
            _ => palette_trigger,
        };
        flyout.set("");
        if modal {
            isolate(false);
            if let Some(node) = origin.get_value() {
                origin.set_value(None);
                if node.tag_name() != "BODY" && node.is_connected() && node.offset_width() > 0 {
                    let _ = node.focus();
                    if node.matches(":focus").unwrap_or(false) {
                        return;
                    }
                }
            }
        }
        if let Some(node) = trigger.get_untracked() {
            let _ = node.focus();
        }
    };
    Effect::new(move |_| {
        if flyout.get() == "palette" {
            if let Some(node) = palette_input.get() {
                let _ = node.focus();
            }
        } else if flyout.get() == "appearance" && appearance.toolbar_open.get() {
            if let Some(node) = appearance_trigger.get() {
                let _ = node.focus();
            }
        }
    });
    let open_wiki = move || {
        if !editor.busy.get_untracked()
            && !editor.vector_pending.get_untracked()
            && !editor.sketch_at_risk.get_untracked()
            && !editor.chronology_at_risk.get_untracked()
        {
            editor.atlas_active.set(false);
            editor.chronology_active.set(false);
        }
    };
    let palette_results =
        Memo::new(move |_| {
            if flyout.get() != "palette" {
                return Vec::new();
            }
            let q = query.with(|q| q.trim().to_lowercase());
            let mut results = Vec::new();
            for (label, action) in [
                ("Open Wiki", PaletteAction::Wiki),
                ("Open Atlas", PaletteAction::Atlas),
                ("Open Timeline", PaletteAction::Timeline),
                ("New article", PaletteAction::NewArticle),
                ("Appearance settings", PaletteAction::Appearance),
            ] {
                if label.to_lowercase().contains(&q) {
                    results.push(PaletteEntry {
                        label: label.into(),
                        detail: "Command".into(),
                        action,
                    });
                }
            }
            if !q.is_empty() {
                editor.catalog.with(|catalog| {
                    results.extend(catalog.suggestions(&q).map(|article| PaletteEntry {
                        label: article.title.clone(),
                        detail: format!("Wiki · {}", article.id),
                        action: PaletteAction::Article(article.id.clone()),
                    }));
                });
                results.extend(atlas.palette_maps(&q).into_iter().map(|(id, title)| {
                    PaletteEntry {
                        label: title,
                        detail: "Map".into(),
                        action: PaletteAction::Map(id),
                    }
                }));
                results.extend(
                    atlas
                        .palette_features(&q)
                        .into_iter()
                        .map(|(target, title)| PaletteEntry {
                            label: title,
                            detail: "Geography · current era".into(),
                            action: PaletteAction::Feature(target),
                        }),
                );
                chronology.open.with(|open| {
                    if let Some(open) = open {
                        results.extend(
                            open.document
                                .events
                                .iter()
                                .filter(|event| event.title.to_lowercase().contains(&q))
                                .take(6)
                                .map(|event| PaletteEntry {
                                    label: event.title.clone(),
                                    detail: "Chronology event".into(),
                                    action: PaletteAction::Event(event.id.clone()),
                                }),
                        );
                    }
                });
            }
            results
        });
    let palette_selected = RwSignal::new(0_usize);
    Effect::new(move |_| {
        let index = palette_selected.get();
        if flyout.get() != "palette" {
            return;
        }
        if let Some(row) = document().get_element_by_id(&format!("lf-result-{index}")) {
            if let Some(list) = row.parent_element() {
                let bounds = list.get_bounding_client_rect();
                let item = row.get_bounding_client_rect();
                if item.top() < bounds.top() || item.bottom() > bounds.bottom() {
                    row.scroll_into_view_with_bool(item.top() < bounds.top());
                }
            }
        }
    });
    Effect::new(move |_| {
        query.track();
        flyout.track();
        palette_selected.set(0);
    });
    let execute_palette = move |action: PaletteAction| {
        if action == PaletteAction::Appearance {
            focus.set(false);
            appearance.toolbar_open.set(true);
            isolate(false);
            origin.set_value(None);
            flyout.set("appearance");
            if let Some(node) = appearance_trigger.get_untracked() {
                let _ = node.focus();
            }
            return;
        }
        if editor.locked() {
            return;
        }
        close_palette();
        match action {
            PaletteAction::Wiki => open_wiki(),
            PaletteAction::Atlas => atlas.enter(),
            PaletteAction::Timeline => chronology.enter(None),
            PaletteAction::NewArticle => {
                open_wiki();
                editor.reset_draft();
            }
            PaletteAction::Article(id) => editor.open(id),
            PaletteAction::Map(id) => atlas.palette_open_map(id),
            PaletteAction::Feature(target) => atlas.open_history_target(target),
            PaletteAction::Event(id) => chronology.enter(Some(id)),
            PaletteAction::Appearance => {}
        }
    };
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
    // Send only one guard update at a time. A delayed clean acknowledgement
    // must never overwrite a newer dirty state. Coalesce changes while waiting.
    let syncing = RwSignal::new(false);
    let guard_warning = RwSignal::new(false);
    Effect::new(move |_| {
        pending.get();
        if syncing.get_untracked() {
            return;
        }
        syncing.set(true);
        spawn_local(async move {
            let mut retried = false;
            loop {
                let value = pending.get_untracked();
                let failed = api::call::<()>(
                    "editor_pending",
                    std::collections::BTreeMap::from([("pending", value)]),
                )
                .await
                .is_err();
                guard_warning.set(failed);
                if pending.get_untracked() != value {
                    retried = false;
                } else if failed && !retried {
                    retried = true;
                } else {
                    break;
                }
            }
            syncing.set(false);
        });
    });
    editor.run(async move {
        let (workspace, warning) =
            api::empty::<(WorkspaceInfo, Option<String>)>("workspace").await?;
        editor.set_workspace(workspace);
        if let Err(e) = editor.list().await {
            return Err(format!(
                "{} Cannot build the article list. Check the workspace and refresh disk. {e}",
                warning.unwrap_or_default()
            ));
        }
        Ok(warning.unwrap_or_default())
    });
    view! {
        <div class="lf-shell lf-material-host" node_ref=shell_node data-theme=move || appearance.theme.get()
            data-performance=move || appearance.performance.get().to_string()
            data-material=move || appearance.material()
            data-motion=move || if appearance.reduced.get() { "reduced" } else { "system" }
            class:lf-focus=move || focus.get()
            class:lf-hide-rail=move || !panels.rail.get()
            class:lf-hide-help=move || !panels.help.get()
            class:lf-hide-context=move || !panels.context.get()
            class:lf-hide-dates=move || !panels.dates.get()
            class:lf-hide-status=move || !panels.status.get()
            class:lf-auto=move || panels.auto_hide.get()
            class:lf-optics=move || lens_ready.get() && panels.glass.get() && !appearance.performance.get() && !appearance.reduced.get()
            class:lf-menu-open=move || matches!(flyout.get(), "workspace" | "new" | "appearance")
            class:lf-toolbar-collapsed=move || !appearance.toolbar_open.get()
            style=move || appearance.style()
            on:click=move |event: web_sys::MouseEvent| {
                let active = flyout.get_untracked();
                if matches!(active, "new" | "workspace" | "appearance" | "panels") {
                    let inside = event.target()
                        .and_then(|target| target.dyn_into::<Element>().ok())
                        .and_then(|element| element.closest(".lf-menu-anchor, .lf-flyout").ok().flatten())
                        .is_some();
                    if !inside {
                        flyout.set("");
                    }
                }
            }
            on:change=move |event: web_sys::Event| {
                if let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                    if target.tag_name() == "SELECT" {
                        let _ = target.set_attribute("data-lf-chosen", "");
                    }
                }
            }
            on:animationend=move |event: leptos::ev::AnimationEvent| {
                if let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) {
                    if target.tag_name() == "SELECT" {
                        let _ = target.remove_attribute("data-lf-chosen");
                    }
                }
            }
            on:keydown=move |event: web_sys::KeyboardEvent| {
                if !event.is_composing() && !event.default_prevented()
                    && event.key() == "Escape" && !flyout.get_untracked().is_empty() {
                    event.prevent_default();
                    close_palette();
                }
            }>
        <Show when=move || panels.glass.get()>
            <img hidden alt="" src="/lf-lens.png" on:load=move |_| lens_ready.set(true)
                on:error=move |_| lens_ready.set(false)/>
        </Show>
        <header class="lf-chrome">
            <div class="lf-title">
                <svg class="lf-logo" viewBox="0 0 32 32" aria-hidden="true"><path fill="currentColor" d="M3 3H17L22 8H9V15H19L14 21H9V29H3Z M19 11L29 11V17L23 23H17L23 17H19Z"/></svg>
                <h1>"Loreforge"</h1>
                <span class="lf-title-spacer" aria-hidden="true"></span>
                <div class="lf-layout-actions">
                    <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || (!focus.get() && !editor.atlas_active.get() && !editor.chronology_active.get() && nav_open.get()).to_string()
                        disabled=move || editor.atlas_active.get() || editor.chronology_active.get()
                        aria-keyshortcuts="Control+Shift+2 Meta+Shift+2"
                        class="lf-tool-icon" title="Navigator" on:click=move |_| toggle_nav()><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h16v16H4zM10 4v16M7 8v8"/></svg><span class="lf-caption">"Navigator"</span></button>
                    <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || (!focus.get() && inspector_open.get()).to_string()
                        aria-keyshortcuts="Control+Shift+3 Meta+Shift+3"
                        class="lf-tool-icon" title="Inspector" on:click=move |_| toggle_inspector()><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M4 4h16v16H4zM14 4v16M17 8v8"/></svg><span class="lf-caption">"Inspector"</span></button>
                </div>
                <div class="lf-menu-anchor lf-panels-anchor">
                    <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" node_ref=panels_trigger aria-controls="lf-panels" aria-expanded=move || (flyout.get() == "panels").to_string()
                        on:click=move |_| flyout.update(|v| *v = if *v == "panels" { "" } else { "panels" })>"Panels"</button>
                    <div id="lf-panels" class="lf-flyout" hidden=move || flyout.get() != "panels"><PanelOptions panels/></div>
                </div>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" node_ref=toolbar_trigger aria-controls="lf-main-toolbar" aria-expanded=move || (appearance.toolbar_open.get() && !focus.get()).to_string()
                    aria-keyshortcuts="Control+Shift+1 Meta+Shift+1" on:click=move |_| toggle_toolbar()>
                    {move || if appearance.toolbar_open.get() && !focus.get() { "Hide tools" } else { "Show tools" }}
                </button>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || focus.get().to_string() aria-keyshortcuts="Control+Shift+4 Meta+Shift+4"
                    class="lf-tool-icon" on:click=move |_| toggle_focus()><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 9V3h6M15 3h6v6M21 15v6h-6M9 21H3v-6M8 12h8"/></svg>{move || if focus.get() { "Exit focus" } else { "Focus" }}</button>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" class="lf-palette-trigger lf-tool-icon" aria-controls="lf-palette" node_ref=palette_trigger aria-label="Command palette" aria-haspopup="dialog" aria-keyshortcuts="Control+k Meta+k"
                    aria-expanded=move || (flyout.get() == "palette").to_string()
                    on:click=move |_| { palette_keyboard.set(false); open_palette(); }><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M17 17l4 4M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 0 1 15 0Z"/></svg>"Search & commands" <kbd>"Ctrl+K"</kbd></button>
            </div>
            <div id="lf-main-toolbar" class="lf-menu" hidden=move || !appearance.toolbar_open.get() || focus.get()>
                <div class="lf-menu-anchor">
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" class="lf-tool-icon" aria-controls="lf-workspace" node_ref=workspace_trigger aria-expanded=move || (flyout.get() == "workspace").to_string()
                        on:click=move |_| flyout.update(|v| *v = if *v == "workspace" { "" } else { "workspace" })><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h7l2 3h9v11H3zM3 6V4h8l2 3h7v2"/></svg>"Workspace"</button>
                    <div id="lf-workspace" class="lf-flyout lf-dropdown" data-surface="floating" hidden=move || flyout.get() != "workspace"><WorkspaceControls editor/></div>
                </div>
                <div class="lf-menu-anchor">
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="primary" aria-controls="lf-new" node_ref=new_trigger class="lf-primary" aria-expanded=move || (flyout.get() == "new").to_string()
                        on:click=move |_| flyout.update(|v| *v = if *v == "new" { "" } else { "new" })>"+ New"</button>
                    <div id="lf-new" class="lf-flyout lf-new" data-surface="floating" hidden=move || flyout.get() != "new">
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| {
                            open_wiki(); editor.reset_draft(); close_palette();
                        }>"Article"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| {
                            vector_launch.set(false); atlas.enter(); close_palette();
                        }>"Map · import PNG"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| {
                            vector_launch.set(true); atlas.enter(); close_palette();
                        }>"Vector map"</button>
                        <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| {
                            chronology.enter(None); close_palette();
                        }>"Event / calendar editor"</button>
                    </div>
                </div>
                <div class="lf-menu-anchor">
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" aria-controls="lf-appearance" node_ref=appearance_trigger aria-expanded=move || (flyout.get() == "appearance").to_string()
                        on:click=move |_| flyout.update(|v| *v = if *v == "appearance" { "" } else { "appearance" })>"Appearance"</button>
                    <div id="lf-appearance" class="lf-flyout lf-dropdown" data-surface="floating" hidden=move || flyout.get() != "appearance"><AppearanceControls appearance/></div>
                </div>

            </div>
        </header>
        <TutorialControls editor atlas chronology/>
        <div class="lf-workbench">
            <nav class="app-tabs lf-rail" aria-label="Sections">
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || (!editor.atlas_active.get() && !editor.chronology_active.get()).to_string()
                    disabled=move || editor.busy.get() || editor.vector_pending.get() || editor.sketch_at_risk.get() || editor.chronology_at_risk.get()
                    on:click=move |_| open_wiki()><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 4h12a2 2 0 0 1 2 2v14H7a2 2 0 0 1-2-2V4Zm0 13h14M9 8h6M9 12h6"/></svg>"Wiki"</button>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || (editor.atlas_active.get() && !vector_section.get()).to_string()
                    disabled=move || editor.locked()
                    on:click=move |_| { vector_launch.set(false); atlas.enter(); }><svg viewBox="0 0 24 24" aria-hidden="true"><path d="m3 5 6-2 6 2 6-2v16l-6 2-6-2-6 2V5Zm6-2v16m6-14v16"/></svg>"Atlas"</button>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || (editor.atlas_active.get() && vector_section.get()).to_string()
                    disabled=move || editor.locked()
                    on:click=move |_| { vector_launch.set(true); atlas.enter(); }><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M6 18 18 6M6 6v12h12M3 3h6v6H3zM15 3h6v6h-6zM3 15h6v6H3zM15 15h6v6h-6z"/></svg>"Vector"</button>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || editor.chronology_active.get().to_string()
                    disabled=move || editor.locked()
                    on:click=move |_| chronology.enter(None)><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 6h18M3 12h18M3 18h18M7 4v4m5 2v4m5 2v4"/></svg>"Timeline"</button>
            </nav>
            <div class="lf-module">
        <main class="lf-wiki" class:lf-no-nav=move || !nav_open.get()
            class:lf-no-inspector=move || !inspector_open.get()
            hidden=move || editor.atlas_active.get() || editor.chronology_active.get()>
            <aside>
                <form on:submit=move |event| {
                    event.prevent_default();
                    editor.run(async move {
                        editor.search_articles().await?;
                        Ok(String::new())
                    });
                }>
                    <label for="article-search">"Search articles"</label>
                    <input class:lf-control=true data-surface="well" id="article-search" prop:value=move || editor.search.get()
                        disabled=move || editor.busy.get()
                        on:input=move |event| editor.search.set(event_target_value(&event))/>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get()>"Search"</button>
                </form>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" class="new lf-tool-icon" disabled=move || editor.locked()
                    on:click=move |_| editor.reset_draft()><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M5 3h10l4 4v14H5zM14 3v5h5M8 12h8M8 16h5"/></svg>"New article"</button>
                <MetadataBrowser editor visible=visible_articles/>
                <nav aria-label="Articles">
                    <For each=move || visible_articles.get() key=|id| id.clone() children=move |id| {
                        let key = id.clone();
                        let selected = id.clone();
                        let current = id.clone();
                        let checked = id.clone();
                        let toggle = id.clone();
                        let checkbox_label = format!("Select {id} for bulk edit");
                        view! {
                            <div class="metadata-article-row">
                                <input class:lf-native-choice=true type="checkbox" aria-label=checkbox_label
                                    disabled=move || editor.locked()
                                    prop:checked=move || editor.selected.with(|s| s.contains(&checked))
                                    on:change=move |event| editor.selected.update(|s| {if event_target_checked(&event) {s.insert(toggle.clone());} else {s.remove(&toggle);}})/>
                                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" class:active=move || editor.draft.with(|draft| draft.id == selected)
                                    aria-current=move || editor.draft.with(|draft| if draft.id == current {"page"} else {"false"})
                                    disabled=move || editor.locked()
                                    on:click=move |_| editor.open(key.clone())>{id}</button>
                            </div>
                        }
                    }/>
                </nav>
            </aside>
            <Divider navigator=true/>
            <ArticleEditor editor atlas chronology show_mentions=Signal::derive(move || inspector_open.get() && !focus.get())/>
        </main>
        <AtlasPanel state=atlas inspector_open vector_launch/>
        <ChronologyPanel state=chronology atlas inspector_open/>
            </div>
        </div>
        <p class="status" role="status" aria-live="polite">
            <span class="lf-message">{move || if editor.busy.get() { "Working…".into() } else { editor.message.get() }}</span>
            <span hidden=move || !guard_warning.get() role="alert">"Close warning unavailable. Save before closing."</span>
            <span class="lf-status-path" tabindex="0" aria-label=move || editor.workspace.with(|w| format!("Workspace path: {}",w.path)) title=move || editor.workspace.with(|w| w.path.clone())>
                {move || editor.workspace.with(|w| w.path.clone())}
            </span>
            <span class="lf-status-mode">{move || if editor.draft.with(Draft::dirty) { "Unsaved article" } else { "Local workspace" }}</span>
        </p>
        <div class="lf-palette-shade" hidden=move || flyout.get() != "palette"
            on:click=move |_| close_palette()></div>
        <section id="lf-palette" class="lf-palette lf-flyout" class:lf-keyboard=move || palette_keyboard.get() aria-label="Search and commands" role="dialog" aria-modal="true"
            hidden=move || flyout.get() != "palette"
            on:keydown=move |event: web_sys::KeyboardEvent| {
                if event.key() != "Tab" { return; }
                let Some(target) = event.target().and_then(|t| t.dyn_into::<Element>().ok()) else { return; };
                let Some(panel) = target.closest(".lf-palette").ok().flatten() else { return; };
                let mut last = panel.query_selector(".lf-palette-results")
                    .ok().flatten().and_then(|results| results.last_element_child());
                while let Some(element) = last.as_ref() {
                    if element.matches("button:not(:disabled)").unwrap_or(false) { break; }
                    last = element.previous_element_sibling();
                }
                let is_first = target.tag_name() == "INPUT";
                let is_last = last.as_ref().is_some_and(|element| element == &target)
                    || (last.is_none() && target.text_content().as_deref() == Some("Close"));
                if event.shift_key() && is_first {
                    event.prevent_default();
                    if let Some(button) = last.and_then(|e| e.dyn_into::<web_sys::HtmlElement>().ok()) {
                        let _ = button.focus();
                    } else if let Some(button) = palette_close.get_untracked() {
                        let _ = button.focus();
                    }
                } else if !event.shift_key() && is_last {
                    event.prevent_default();
                    if let Some(input) = palette_input.get_untracked() {
                        let _ = input.focus();
                    }
                }
            }>
            <div class="controls">
                <input class:lf-control=true data-surface="well" node_ref=palette_input aria-label="Search commands and articles" placeholder="Find articles, maps, events or commands…"
                    prop:value=move || query.get() on:input=move |event| query.set(event_target_value(&event))
                    on:keydown=move |event: web_sys::KeyboardEvent| {
                        if event.is_composing() { return; }
                        let count = palette_results.with(Vec::len);
                        match event.key().as_str() {
                            "ArrowDown" if count > 0 => {
                                event.prevent_default();
                                palette_selected.update(|i| *i = (*i + 1).min(count - 1));
                            }
                            "ArrowUp" => {
                                event.prevent_default();
                                palette_selected.update(|i| *i = i.saturating_sub(1));
                            }
                            "Enter" => {
                                event.prevent_default();
                                if let Some(entry) = palette_results.with(|items| items.get(palette_selected.get_untracked()).cloned()) {
                                    execute_palette(entry.action);
                                }
                            }
                            _ => {}
                        }
                    }/>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" node_ref=palette_close on:click=move |_| close_palette()>"Close"</button>
            </div>
            <span class="lf-sr-only" role="status" aria-atomic="true">{move || {
                let index = palette_selected.get();
                palette_results.with(|items| {
                    items.get(index).map_or_else(|| "No matching results".to_owned(), |row| {
                        let blocked = row.action != PaletteAction::Appearance && editor.locked();
                        format!("{} of {}, {}, {}{}", index + 1, items.len(), row.label, row.detail,
                            if blocked { ", unavailable until edits are resolved" } else { "" })
                    })
                })
            }}</span>
            <div class="lf-palette-results">
                {move || palette_results.get().into_iter().enumerate().map(|(i, entry)| {
                    let action = entry.action;
                    let always_available = action == PaletteAction::Appearance;
                    view! { <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" id=format!("lf-result-{i}") class:lf-current=move || palette_selected.get() == i
                        disabled=move || !always_available && editor.locked()
                        on:click=move |_| execute_palette(action.clone())>{entry.label}<small>{entry.detail}</small></button> }
                }).collect_view()}
                <p hidden=move || !palette_results.with(Vec::is_empty)>"No matching commands or loaded world records."</p>
            </div>
            <small hidden=move || !editor.locked()>"Navigation is unavailable during an operation or unresolved edit. Finish it or cancel the preview first."</small>
            <small>"Arrow keys or Tab to select · Enter to open · Esc to dismiss. Maps and events use loaded data."</small>
        </section>
        </div>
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
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.run(async move {
                    let selected = editor.empty::<Option<WorkspaceInfo>>("choose_workspace").await?;
                    if let Some(info) = selected {
                        editor.set_workspace(info);
                        commit_message.set(String::new());
                        editor.list().await?;
                    }
                    Ok(String::new())
                })>"Choose workspace"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || editor.workspace.with(|info| info.is_default)
                    on:click=move |_| editor.run(async move {
                        editor.set_workspace(editor.empty("default_workspace").await?);
                        commit_message.set(String::new());
                        editor.list().await?;
                        Ok("Opened the default workspace.".into())
                    }) class="lf-tool-icon"><svg viewBox="0 0 24 24" aria-hidden="true"><path d="M3 4h18v5H3zM5 9v11h14V9M10 13h4"/></svg>"Default workspace"</button>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.run(async move {
                    editor.set_workspace(editor.empty("refresh").await?);
                    editor.list().await?;
                    Ok("Refreshed from disk.".into())
                })>"Refresh disk"</button>
                <Show when=move || editor.workspace.with(|info| info.is_sample)>
                    <span class="sample-label">"Sample · Sere Basin"</span>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.run(async move {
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
                    <input class:lf-control=true data-surface="well" aria-label="Commit message" placeholder="Commit message"
                        prop:value=move || commit_message.get()
                        disabled=move || editor.locked()
                        on:input=move |event| commit_message.set(event_target_value(&event))/>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || commit_message.with(|msg| msg.trim().is_empty())>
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
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.sync("pull")>"Pull"</button>
                    <label>
                        <input class:lf-native-choice=true type="checkbox" prop:checked=move || editor.private_confirmed.get()
                            disabled=move || editor.busy.get()
                            on:change=move |event| editor.private_confirmed.set(event_target_checked(&event))/>
                        "I verified this repository is private"
                    </label>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || !editor.private_confirmed.get()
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
    show_mentions: Signal<bool>,
) -> impl IntoView {
    let mode = editor.article_mode;
    let tabs = RwSignal::new(Vec::<(String, String)>::new());
    let tab_generation = RwSignal::new(0_u32);
    let tab_source = Memo::new(move |_| {
        (
            editor.workspace.with(|w| w.generation),
            editor.draft.with(|d| (d.id.clone(), d.expected.is_some())),
        )
    });
    Effect::new(move |_| {
        let (generation, (slug, saved)) = tab_source.get();
        if tab_generation.get_untracked() != generation {
            tabs.set(Vec::new());
            tab_generation.set(generation);
        }
        if saved {
            if let Some(target) = editor.current_route() {
                tabs.update(|items| {
                    if let Some(tab) = items.iter_mut().find(|(id, _)| *id == target) {
                        tab.1 = slug;
                    } else {
                        if items.len() >= 12 {
                            items.remove(0);
                        }
                        items.push((target, slug));
                    }
                });
            }
        }
    });
    let lookup = editor.catalog;
    let preview = Memo::new(move |_| {
        if editor.atlas_active.get() || editor.chronology_active.get() || mode.get() == "edit" {
            return String::new();
        }
        lookup.with(|lookup| {
            editor
                .draft
                .with(|draft| markdown::render_with_resolver(&draft.body, &lookup.resolver()).html)
        })
    });
    let mentions = Memo::new(move |_| {
        if !show_mentions.get() || editor.atlas_active.get() || editor.chronology_active.get() {
            return BTreeSet::new();
        }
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
        <section class="editor lf-article" aria-label="Article editor">
            <div class="lf-article-header">
            <div class="lf-document-tab" role="group" aria-label="Open articles">
                <For each=move || tabs.get() key=|(target, slug)| (target.clone(), slug.clone()) children=move |(target, slug)| {
                    let close_id = target.clone();
                    let current = slug.clone();
                    let closing = slug.clone();
                    let close_label = format!("Close {slug} tab");
                    view! {
                        <div class="lf-document-item">
                            <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-pressed=move || editor.draft.with(|d| d.id == current && d.expected.is_some()).to_string()
                                disabled=move || editor.locked() on:click=move |_| {
                                    let route = target.clone();
                                    if route.starts_with("id:") {
                                        editor.follow(route);
                                    } else if let Some(id) = editor.catalog.with_untracked(|lookup| {
                                        match lookup.resolver().resolve(&route) {
                                            Resolution::Found(article) => Some(article.id.clone()),
                                            _ => None,
                                        }
                                    }) {
                                        editor.open(id);
                                    }
                                }>{slug}</button>
                            <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" aria-label=close_label disabled=move || editor.locked()
                                on:click=move |_| {
                                    if editor.draft.with_untracked(|d| d.id == closing && d.expected.is_some()) {
                                        editor.reset_draft();
                                    }
                                    tabs.update(|items| items.retain(|(id, _)| id != &close_id));
                                }>"×"</button>
                        </div>
                    }
                }/>
                <span>{move || editor.draft.with(|d| {
                    if d.expected.is_none() && d.id.is_empty() { "Untitled article".into() }
                    else if d.expected.is_none() { d.id.clone() }
                    else { String::new() }
                })}</span>
                <span>{move || if editor.draft.with(Draft::dirty) { " • Unsaved" } else { "" }}</span>
            </div>
            <div class="controls">
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" disabled=move || editor.locked() || editor.back.with(Vec::is_empty)
                    on:click=move |_| editor.navigate(true)>"Back"</button>
                <button class:lf-control=true class:lf-action=true data-surface="flat" data-intent="normal" disabled=move || editor.locked() || editor.forward.with(Vec::is_empty)
                    on:click=move |_| editor.navigate(false)>"Forward"</button>
            </div>
            <label for="article-slug">"Article slug"</label>
            <input class:lf-control=true data-surface="well" id="article-slug" placeholder="article-slug"
                prop:value=move || editor.draft.with(|draft| draft.id.clone())
                disabled=move || editor.busy.get() || editor.draft.with(|draft| draft.expected.is_some())
                on:input=move |event| editor.draft.update(|draft| draft.id = event_target_value(&event))/>
            <Show when=move || editor.draft.with(|draft| draft.expected.is_some())>
                <details class="lf-rename"><summary>"Rename / move"</summary>
                <form class="controls" on:submit=move |event| {
                    event.prevent_default();
                    editor.rename(rename_to.get_untracked());
                    rename_to.set(String::new());
                }>
                    <input class:lf-control=true data-surface="well" aria-label="New article slug" placeholder="New slug" prop:value=move || rename_to.get()
                        disabled=move || editor.locked() on:input=move |event| rename_to.set(event_target_value(&event))/>
                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() || !rename_to.with(|s| loreforge_core::valid_id(s))>"Rename / move article"</button>
                </form>
                </details>
            </Show>
            <div class="controls lf-view-switch lf-material-group" data-surface="well" data-density="compact" role="group" aria-label="Article view">
                {["edit", "read", "split"].into_iter().zip(["Edit", "Read", "Split"]).map(|(key, label)| view! {
                    <crate::material::Action name=crate::material::Name::new(format!("lf-view-{key}"),label)
                        surface=crate::material::Surface::Flat intent=crate::material::Intent::Normal
                        state=crate::material::ButtonState { pressed:Some(Signal::derive(move || mode.get()==key)), ..Default::default() }
                        activate=Callback::new(move |()| mode.set(key))/>
                }).collect_view()}
            </div>
            <div class="controls lf-save-row">
                <crate::material::Action name=crate::material::Name::new("lf-save-article","Save")
                    surface=crate::material::Surface::Raised intent=crate::material::Intent::Primary
                    state=crate::material::ButtonState { busy:Some(editor.busy.into()),
                        disabled:Some(Signal::derive(move || editor.draft.with(|draft| !draft.dirty() || draft.id.is_empty()))), ..Default::default() }
                    activate=Callback::new(move |()| editor.save())/>
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.busy.get() || !editor.draft.with(|d| d.dirty() && d.expected.is_some())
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
                <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="danger" disabled=move || editor.busy.get() || !editor.draft.with(Draft::dirty) on:click=move |_| {
                    editor.draft.update(|draft| {
                        if let Some(expected) = &draft.expected {
                            draft.body.clone_from(expected);
                        } else {
                            *draft = Draft::default();
                        }
                    });
                }>"Discard edits"</button>
            </div>
            </div>
            <div class="lf-article-body">
            <div class="panes" class:lf-split=move || mode.get() == "split">
                <div hidden=move || mode.get() == "read">
                    <label for="article-body">"Markdown"</label>
                    <textarea class:lf-control=true data-surface="paper" id="article-body" node_ref=textarea placeholder="# Article title"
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
                                    <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" type="button" on:click=move |_| {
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
                <div hidden=move || mode.get() == "edit">
                    <h2>"Preview"</h2>
                    <div class="preview" inner_html=move || preview.get() on:click=move |event: web_sys::MouseEvent| {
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
            </div>
            <Divider navigator=false/>
            <aside class="lf-article-inspector" aria-label="Article properties and relationships">
            <h2>"Inspector"</h2>
            <MetadataPanel editor atlas/>
            <Show when=move || !editor.backlinks.with(Vec::is_empty)>
                <h2>"Backlinks"</h2>
                <div class="controls">
                    <For each=move || editor.backlinks.get() key=|id| id.clone() children=move |id| {
                        let key = id.clone();
                        view! { <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.open(key.clone())>{id}</button> }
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
                            view! { <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.open(target.clone())>{id}</button> }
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
            </aside>
        </section>
    }
}

#[component]
fn History(editor: Editor) -> impl IntoView {
    view! {
        <Show when=move || editor.workspace.with(|info| info.is_git) && editor.draft.with(|draft| draft.expected.is_some())>
            <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| editor.run(async move {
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
                                    view! { <button class:lf-control=true class:lf-action=true data-surface="raised" data-intent="normal" disabled=move || editor.locked() on:click=move |_| {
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
