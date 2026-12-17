use std::{
    fs::{self, File},
    io::ErrorKind,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::{
    git::{Direction, Git},
    store::{error, write_atomic, Store},
    Article, GitTarget, Outcome, Revision, WorkspaceInfo,
};

#[derive(Deserialize, Serialize)]
struct Preferences {
    selected: PathBuf,
}

pub struct Workspaces {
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
        let lock = File::options()
            .create(true)
            .truncate(false)
            .read(true)
            .write(true)
            .open(data_dir.join("workspace.lock"))
            .map_err(error)?;
        lock.try_lock()
            .map_err(|e| format!("Cannot acquire the Loreforge workspace lock: {e}"))?;
        let preferences = data_dir.join("workspace.json");
        let default_root = data_dir.join("world");
        fs::create_dir_all(&default_root).map_err(error)?;
        let (selected, warning) = match fs::read(&preferences) {
            Ok(bytes) => {
                let opened = serde_json::from_slice::<Preferences>(&bytes)
                    .map_err(error)
                    .and_then(|prefs| open_selection(&prefs.selected, &data_dir, &default_root));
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
        Ok(self.info())
    }

    pub fn info(&self) -> WorkspaceInfo {
        let root = self.store.root();
        let (is_git, git, git_note) = match Git::open(root) {
            Ok(git) => match git.target() {
                Ok(target) => (true, Some(target), None),
                Err(e) => (true, None, Some(e)),
            },
            Err(e) => (false, None, Some(e)),
        };
        WorkspaceInfo {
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
        match Git::open_optional(self.store.root())? {
            Some(git) => git.history(id),
            None => Ok(Vec::new()),
        }
    }

    pub fn revision(&self, id: &str, commit: &str) -> Result<Article, String> {
        Git::open(self.store.root())?.revision(id, commit)
    }

    pub fn commit_articles(&mut self, message: &str) -> Result<Outcome, String> {
        self.store.validate_articles()?;
        let git = Git::open(self.store.root())?;
        let message = git.commit_articles(message)?;
        Ok(self.refresh_after_git(message))
    }

    pub fn sync(&mut self, direction: Direction, target: &GitTarget) -> Result<Outcome, String> {
        let git = Git::open(self.store.root())?;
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
    if !root.is_dir() {
        return Err("Select an existing folder.".into());
    }
    if root != default_root && (root.starts_with(data_dir) || data_dir.starts_with(&root)) {
        return Err("Select a folder outside Loreforge's application data directory.".into());
    }
    Store::open(root)
}
