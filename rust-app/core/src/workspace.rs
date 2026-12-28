use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    atlas::{self, storage::Atlas, DraftAction, Edit, FeatureLink, MapSummary, OpenMap},
    chronology::{storage::ChronologyStore, ChronologyAction, ChronologyEdit, OpenChronology},
    git::{Direction, Git},
    sample,
    store::{absent_or_metadata, error, write_atomic, Store},
    Article, GitTarget, Outcome, Revision, WorkspaceInfo,
};

#[derive(Deserialize, Serialize)]
struct Preferences {
    selected: PathBuf,
}

pub struct Workspaces {
    generation: u32,
    preferences: PathBuf,
    default_root: PathBuf,
    data_dir: PathBuf,
    store: Store,
    regular_root: PathBuf,
    // One writer across desktop instances using the same application data directory.
    _lock: File,
    vertex: Option<atlas::storage::VertexSession>,
    plan: Option<(u32, atlas::storage::Plan)>,
}

impl Workspaces {
    pub fn open(data_dir: &Path) -> Result<(Self, Option<String>), String> {
        fs::create_dir_all(data_dir).map_err(error)?;
        let data_dir = fs::canonicalize(data_dir).map_err(error)?;
        let lock_path = data_dir.join("workspace.lock");
        let preferences = data_dir.join("workspace.json");
        for path in [&lock_path, &preferences] {
            if absent_or_metadata(path)?.is_some_and(|m| !m.is_file()) {
                return Err("Application state must use regular files.".into());
            }
        }
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(lock_path)
            .map_err(error)?;
        lock.try_lock()
            .map_err(|e| format!("Cannot acquire the Loreforge workspace lock: {e}"))?;
        let default_root = data_dir.join("world");
        if absent_or_metadata(&default_root)?.is_none() {
            fs::create_dir(&default_root).map_err(error)?;
        }
        let (selected, warning) = match fs::read(&preferences) {
            Ok(bytes) => {
                let opened = serde_json::from_slice::<Preferences>(&bytes)
                    .map_err(error)
                    .and_then(|prefs| {
                        if fs::canonicalize(&prefs.selected).map_err(error)? != prefs.selected {
                            return Err("Saved workspace path now resolves elsewhere.".into());
                        }
                        open_selection(&prefs.selected, &data_dir, &default_root)
                    });
                match opened {
                    Ok(store) => (store, None),
                    Err(e) => (
                        Store::open(default_root.clone())?,
                        Some(format!(
                            "Opened the default workspace because the saved selection failed: {e}"
                        )),
                    ),
                }
            }
            Err(e) if e.kind() == ErrorKind::NotFound => (Store::open(default_root.clone())?, None),
            Err(e) => (
                Store::open(default_root.clone())?,
                Some(format!(
                    "Opened the default workspace because its selection could not be read: {e}"
                )),
            ),
        };
        Ok((
            Self {
                generation: 1,
                preferences,
                default_root,
                data_dir,
                regular_root: selected.root().to_path_buf(),
                store: selected,
                _lock: lock,
                plan: None,
                vertex: None,
            },
            warning,
        ))
    }

    pub fn select(&mut self, path: Option<&Path>) -> Result<WorkspaceInfo, String> {
        let store = open_selection(
            path.unwrap_or(&self.default_root),
            &self.data_dir,
            &self.default_root,
        )?;
        let bytes = serde_json::to_vec_pretty(&Preferences {
            selected: store.root().to_path_buf(),
        })
        .map_err(error)?;
        write_atomic(&self.preferences, &bytes, false, || Ok(()))?;
        self.regular_root = store.root().to_path_buf();
        Ok(self.activate(store))
    }

    pub fn open_sample(&mut self, reset: bool) -> Result<WorkspaceInfo, String> {
        let store = sample::open(&self.data_dir, reset)?;
        Ok(self.activate(store))
    }

    pub fn leave_sample(&mut self) -> Result<WorkspaceInfo, String> {
        if !self.is_sample() {
            return Err("The sample workspace is not open.".into());
        }
        if fs::canonicalize(&self.regular_root).map_err(error)? != self.regular_root {
            return Err(
                "The previous workspace path was redirected. Select the intended folder again."
                    .into(),
            );
        }
        let store = open_selection(&self.regular_root, &self.data_dir, &self.default_root)?;
        Ok(self.activate(store))
    }

    fn is_sample(&self) -> bool {
        self.store
            .root()
            .starts_with(sample::copies(&self.data_dir))
    }

    fn require_regular(&self) -> Result<(), String> {
        if self.is_sample() {
            return Err("Git operations are disabled in the sample workspace.".into());
        }
        Ok(())
    }

    fn activate(&mut self, store: Store) -> WorkspaceInfo {
        self.vertex = None;
        self.plan = None;
        self.store = store;
        self.generation = self.generation.wrapping_add(1);
        self.info()
    }

    /// Check under the same service lock as the operation, including after a folder picker.
    pub fn check_generation(&self, generation: u32) -> Result<(), String> {
        if generation != self.generation {
            return Err("The workspace changed. Reopen it before continuing.".into());
        }
        Ok(())
    }

    pub fn info(&self) -> WorkspaceInfo {
        let root = self.store.root();
        let is_sample = self.is_sample();
        let (is_git, git, git_note) = match self
            .require_regular()
            .and_then(|_| self.store.verify_root())
            .and_then(|_| Git::open(root))
        {
            Ok(git) => match git.target() {
                Ok(target) => (true, Some(target), None),
                Err(e) => (true, None, Some(e)),
            },
            Err(e) => (false, None, Some(e)),
        };
        WorkspaceInfo {
            generation: self.generation,
            path: root.display().to_string(),
            is_default: root == self.default_root,
            is_sample,
            is_git,
            git,
            git_note,
        }
    }

    pub fn refresh(&mut self) -> Result<WorkspaceInfo, String> {
        self.store.refresh()?;
        Ok(self.info())
    }

    pub fn search(&mut self, query: &str) -> Result<Vec<String>, String> {
        self.store.search(query)
    }

    pub fn article(&self, id: &str) -> Result<Article, String> {
        self.store.article(id)
    }

    pub fn backlinks(&mut self, id: &str) -> Result<Vec<String>, String> {
        self.store.backlinks(id)
    }

    pub fn article_catalog(&mut self) -> Result<Vec<crate::links::ArticleSummary>, String> {
        self.store.catalog()
    }

    pub fn metadata_index(&mut self) -> Result<crate::metadata::Index, String> {
        let mut index = self.store.metadata_index()?;
        // Use only the authoritative saved chronology, not its recoverable draft.
        if let Ok(Some(bytes)) = atlas::storage::read(
            &self.store.root().join(crate::chronology::storage::FILE),
            crate::chronology::storage::MAX_BYTES,
        ) {
            if let Ok(doc) = crate::chronology::storage::parse(&bytes) {
                index.calendars = doc.calendars;
            }
        }
        Ok(index)
    }

    pub fn edit_metadata_registry(
        &self,
        expected: Option<String>,
        edit: crate::metadata::RegistryEdit,
    ) -> Result<Outcome, String> {
        self.store.edit_registry(expected, edit)?;
        Ok(Outcome {
            message: "Metadata registry saved.".into(),
            index_warning: None,
        })
    }

    pub fn bulk_tags(
        &mut self,
        ids: Vec<String>,
        tag: &str,
        add: bool,
        expected: Option<String>,
    ) -> Result<Outcome, String> {
        self.store.bulk_tags(ids, tag, add, expected)
    }

    pub fn rename_article(
        &mut self,
        from: &str,
        to: &str,
        expected: String,
    ) -> Result<Outcome, String> {
        self.store.rename(from, to, expected)
    }

    pub fn save(&mut self, article: Article, expected: Option<String>) -> Result<Outcome, String> {
        self.store.save(article, expected)
    }

    pub fn history(&self, id: &str) -> Result<Vec<Revision>, String> {
        if self.is_sample() {
            return Ok(Vec::new());
        }
        self.store.verify_root()?;
        match Git::open_optional(self.store.root())? {
            Some(git) => git.history(id),
            None => Ok(Vec::new()),
        }
    }

    pub fn revision(&self, id: &str, commit: &str) -> Result<Article, String> {
        self.require_regular()?;
        self.store.verify_root()?;
        Git::open(self.store.root())?.revision(id, commit)
    }

    fn atlas(&self) -> Atlas<'_> {
        Atlas {
            store: &self.store,
            data: &self.data_dir,
        }
    }

    pub fn plan_vector(
        &mut self,
        req: atlas::vector::Request,
    ) -> Result<atlas::vector::View, String> {
        use atlas::{
            storage::VertexSession,
            vector::{Command, Request},
        };
        // Take ownership: an I/O error must never leave a partially applied cache.
        let cache = self.vertex.take();
        if !matches!(req, Request::Apply { .. }) {
            self.plan = None
        }
        match req {
            Request::Open { map } => {
                drop(cache);
                let c = VertexSession::open(&self.atlas(), &map)?;
                let v = c.initial();
                self.vertex = Some(c);
                Ok(v)
            }
            Request::Plan {
                ref map,
                ref expected,
                ref era,
                ref command,
            } if matches!(**command, Command::MoveVertex { .. }) => {
                let Command::MoveVertex { id, point } = command.as_ref() else {
                    unreachable!()
                };
                let mut c = match cache {
                    Some(c) if c.matches(map, expected) => c,
                    _ => VertexSession::open(&self.atlas(), map)?,
                };
                if !c.matches(map, expected) {
                    return Err("Map revision changed".into());
                }
                let v = c.plan(era, id, *point)?;
                self.vertex = Some(c);
                Ok(v)
            }
            Request::History {
                ref map,
                ref expected,
                ref action_kind,
            } if matches!(action_kind.as_str(), "undo" | "redo" | "save") => {
                if let Some(mut c) = cache.filter(|c| c.matches(map, expected)) {
                    if action_kind == "save" {
                        let v = c.save(&self.atlas())?;
                        self.vertex = Some(c);
                        return Ok(v);
                    }
                    if let Some(v) = c.history(&self.atlas(), action_kind == "redo")? {
                        self.vertex = Some(c);
                        return Ok(v);
                    }
                }
                self.vector(req)
            }
            Request::Plan {
                map,
                expected,
                era,
                command,
            } => {
                drop(cache);
                let plan = self
                    .atlas()
                    .plan(&map, &expected, |doc| doc.apply(&era, *command))?;
                Ok(self.hold(plan))
            }
            Request::Apply { receipt } => {
                if let Some(mut c) = cache.filter(|c| c.pending()) {
                    let v = c.commit(&self.atlas(), &receipt)?;
                    self.vertex = Some(c);
                    return Ok(v);
                }
                let (generation, plan) = self.plan.take().ok_or("Preview expired")?;
                self.check_generation(generation)?;
                self.atlas().accept(plan, &receipt)
            }
            req => {
                drop(cache);
                self.vector(req)
            }
        }
    }
    fn hold(&mut self, plan: atlas::storage::Plan) -> atlas::vector::View {
        let v = plan.preview.clone();
        self.vertex = None;
        self.plan = Some((self.generation, plan));
        v
    }
    pub fn vector_sketch(
        &self,
        map: &str,
        era: &str,
        action: atlas::vector::SketchAction,
    ) -> Result<atlas::vector::SketchState, String> {
        self.atlas().sketch(map, era, action)
    }
    pub fn vector_file(
        &mut self,
        map: &str,
        expected: &str,
        era: &str,
        kind: &str,
        path: &Path,
    ) -> Result<atlas::vector::View, String> {
        if kind == "export" {
            return self.atlas().export_vector(map, expected, era, path);
        }
        let p = self.atlas().import_vector(map, expected, era, kind, path)?;
        Ok(self.hold(p))
    }
    pub fn vector(&self, request: atlas::vector::Request) -> Result<atlas::vector::View, String> {
        self.atlas().vector(request)
    }
    pub fn atlas_targets(&self, id: &str) -> Result<atlas::document::Catalog, String> {
        self.atlas()
            .catalog(id)?
            .map(|p| p.1)
            .ok_or("Missing saved map".into())
    }
    pub fn atlas_maps(&self) -> Result<Vec<MapSummary>, String> {
        self.atlas().maps()
    }

    pub fn atlas_open(&self, id: &str) -> Result<OpenMap, String> {
        self.atlas().open(id)
    }

    pub fn atlas_import(&self, source: &Path, title: String) -> Result<OpenMap, String> {
        self.atlas().import(source, title)
    }

    pub fn atlas_edit(&self, id: &str, expected: &str, edit: Edit) -> Result<OpenMap, String> {
        self.atlas().edit(id, expected, edit)
    }

    pub fn atlas_action(
        &self,
        id: &str,
        expected: &str,
        action: DraftAction,
    ) -> Result<Option<OpenMap>, String> {
        self.atlas().action(id, expected, action)
    }

    pub fn atlas_delete(&mut self, id: &str, expected: &str) -> Result<(), String> {
        self.atlas().delete(id, expected)?;
        self.vertex = None;
        self.plan = None;
        Ok(())
    }

    pub fn atlas_tile(&self, asset: &str, z: u32, x: u32, y: u32) -> Result<Vec<u8>, String> {
        self.atlas().tile(asset, z, x, y)
    }

    pub fn atlas_links(&self, stable: &str, offset: usize) -> Result<Vec<FeatureLink>, String> {
        self.atlas().links(stable, offset)
    }

    pub fn atlas_article_slug(&mut self, stable: &str) -> Result<String, String> {
        if !atlas::stable_id(stable) {
            return Err("Invalid stable article ID.".into());
        }
        self.store.article_for_atlas_id(stable)
    }

    pub fn atlas_bind_article(&mut self, slug: &str) -> Result<String, String> {
        let article = self.store.article(slug)?;
        if let Some(id) = atlas::article_id(&article.body) {
            let id = id.to_owned();
            if self.store.article_for_atlas_id(&id)? != slug {
                return Err("Article identity changed. Refresh disk and retry.".into());
            }
            return Ok(id);
        }
        let id = atlas::storage::new_id();
        let body = atlas::attach_article_id(&article.body, &id);
        if atlas::article_id(&body) != Some(id.as_str()) {
            return Err(
                "Close unfinished Markdown code or HTML blocks before linking this article.".into(),
            );
        }
        self.store.save(
            Article {
                id: article.id,
                body,
            },
            Some(article.body),
        )?;
        Ok(id)
    }

    fn chronology(&self) -> ChronologyStore<'_> {
        ChronologyStore {
            store: &self.store,
            data: &self.data_dir,
        }
    }

    pub fn chronology_open(&self) -> Result<OpenChronology, String> {
        self.chronology().open()
    }

    pub fn chronology_edit(
        &self,
        expected: &str,
        edit: ChronologyEdit,
    ) -> Result<OpenChronology, String> {
        self.chronology().edit(expected, edit)
    }

    pub fn chronology_action(
        &self,
        expected: &str,
        action: ChronologyAction,
    ) -> Result<OpenChronology, String> {
        self.chronology().action(expected, action)
    }

    pub fn commit_chronology(&self, message: &str) -> Result<Outcome, String> {
        self.require_regular()?;
        let _writer = self.store.begin_write()?;
        self.chronology().validate_clean()?;
        let git = Git::open(self.store.root())?;
        Ok(Outcome {
            message: git.commit_chronology(message)?,
            index_warning: None,
        })
    }

    pub fn commit_atlas(&mut self, message: &str) -> Result<Outcome, String> {
        self.require_regular()?;
        let _writer = self.store.begin_write()?;
        self.atlas().validate_tree(true)?;
        let git = Git::open(self.store.root())?;
        Ok(Outcome {
            message: git.commit_atlas(message)?,
            index_warning: None,
        })
    }

    pub fn commit_articles(&mut self, message: &str) -> Result<Outcome, String> {
        self.require_regular()?;
        let _writer = self.store.begin_write()?;
        self.store.invalidate();
        self.store.validate_articles()?;
        self.store.metadata_registry()?;
        let git = Git::open(self.store.root())?;
        let message = git.commit_articles(message)?;
        Ok(self.refresh_after_git(message))
    }

    pub fn sync(&mut self, direction: Direction, target: &GitTarget) -> Result<Outcome, String> {
        self.require_regular()?;
        let _writer = self.store.begin_write()?;
        self.store.invalidate();
        let git = Git::open(self.store.root())?;
        self.store.validate_articles()?;
        self.store.metadata_registry()?;
        self.atlas().validate_tree(false)?;
        self.chronology().validate_clean()?;
        let message = git.sync(direction, target)?;
        Ok(self.refresh_after_git(message))
    }

    fn refresh_after_git(&mut self, message: String) -> Outcome {
        let index_warning = self
            .store
            .refresh()
            .err()
            .map(|e| format!("Git operation completed. Index needs refresh: {e}"));
        Outcome {
            message,
            index_warning,
        }
    }
}

fn open_selection(path: &Path, data_dir: &Path, default_root: &Path) -> Result<Store, String> {
    let root = fs::canonicalize(path).map_err(error)?;
    if path == default_root && root != default_root {
        return Err("The default workspace must not be a link.".into());
    }
    if !root.is_dir() {
        return Err("Select an existing folder.".into());
    }
    if root != default_root && (root.starts_with(data_dir) || data_dir.starts_with(&root)) {
        return Err("Select a folder outside Loreforge's application data directory.".into());
    }
    let mut store = Store::open(root)?;
    store.refresh()?;
    Ok(store)
}
