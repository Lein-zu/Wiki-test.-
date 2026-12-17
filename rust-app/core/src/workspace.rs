use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    git::{Direction, Git},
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
    // One writer across desktop instances using the same application data directory.
    _lock: File,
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
                store: selected,
                _lock: lock,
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
        self.store = store;
        self.generation = self.generation.wrapping_add(1);
        Ok(self.info())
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
        let (is_git, git, git_note) = match self.store.verify_root().and_then(|_| Git::open(root)) {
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

    pub fn save(&mut self, article: Article, expected: Option<String>) -> Result<Outcome, String> {
        self.store.save(article, expected)
    }

    pub fn history(&self, id: &str) -> Result<Vec<Revision>, String> {
        self.store.verify_root()?;
        match Git::open_optional(self.store.root())? {
            Some(git) => git.history(id),
            None => Ok(Vec::new()),
        }
    }

    pub fn revision(&self, id: &str, commit: &str) -> Result<Article, String> {
        self.store.verify_root()?;
        Git::open(self.store.root())?.revision(id, commit)
    }

    pub fn commit_articles(&mut self, message: &str) -> Result<Outcome, String> {
        let _writer = self.store.begin_write()?;
        self.store.invalidate();
        self.store.validate_articles()?;
        let git = Git::open(self.store.root())?;
        let message = git.commit_articles(message)?;
        Ok(self.refresh_after_git(message))
    }

    pub fn sync(&mut self, direction: Direction, target: &GitTarget) -> Result<Outcome, String> {
        let _writer = self.store.begin_write()?;
        self.store.invalidate();
        let git = Git::open(self.store.root())?;
        self.store.validate_articles()?;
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
