use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, Metadata},
    io::{ErrorKind, Read, Write},
    path::{Path, PathBuf},
};

use rusqlite::{params, Connection, Transaction};
use same_file::Handle;

use crate::{
    links::{self, ArticleSummary},
    markdown, metadata, valid_id, Article, Outcome,
};

// Unlock even when a Git subprocess inherited the descriptor during fork.
pub(crate) struct Writer {
    _handle: Handle,
}
#[cfg(unix)]
impl Drop for Writer {
    fn drop(&mut self) {
        let _ = self._handle.as_file().unlock();
    }
}
pub(crate) struct Store {
    root: PathBuf,
    identity: Handle,
    index: Connection,
    index_dirty: bool,
}

impl Store {
    pub(crate) fn open(root: PathBuf) -> Result<Self, String> {
        let identity = directory_handle(&root)?;
        let index = Connection::open_in_memory().map_err(error)?;
        index
            .execute_batch(
                "PRAGMA temp_store = MEMORY;
                 CREATE VIRTUAL TABLE articles USING fts5(id, body);
                 CREATE TABLE documents (rowid INTEGER PRIMARY KEY, id TEXT UNIQUE NOT NULL, atlas_id TEXT, summary TEXT NOT NULL, metadata TEXT NOT NULL);
                 CREATE INDEX article_atlas_id ON documents(atlas_id);
                 CREATE TABLE names (key TEXT NOT NULL, article TEXT NOT NULL, PRIMARY KEY(key,article)) WITHOUT ROWID;
                 CREATE INDEX names_by_article ON names(article);
                 CREATE TABLE links (
                     source TEXT NOT NULL, target TEXT NOT NULL,
                     PRIMARY KEY (target, source)
                 ) WITHOUT ROWID;
                 CREATE INDEX outgoing ON links(source);",
            )
            .map_err(error)?;
        Ok(Self {
            root,
            identity,
            index,
            index_dirty: true,
        })
    }

    pub(crate) fn root(&self) -> &Path {
        &self.root
    }

    pub(crate) fn verify_root(&self) -> Result<(), String> {
        if directory_handle(&self.root)? != self.identity {
            return Err("The workspace was replaced. Select the folder again.".into());
        }
        Ok(())
    }

    // Hold an independent directory descriptor for the mutation, without writing
    // lock files into the Git tree. The app-data lock also covers Windows.
    pub(crate) fn begin_write(&self) -> Result<Writer, String> {
        let handle = directory_handle(&self.root)?;
        if handle != self.identity {
            return Err("The workspace was replaced. Select the folder again.".into());
        }
        #[cfg(unix)]
        handle
            .as_file()
            .try_lock()
            .map_err(|e| format!("Cannot lock the workspace for writing: {e}"))?;
        Ok(Writer { _handle: handle })
    }

    pub(crate) fn invalidate(&mut self) {
        self.index_dirty = true;
    }

    pub(crate) fn refresh(&mut self) -> Result<(), String> {
        self.index_dirty = true;
        let directory = self.article_dir(false)?;
        let tx = self.index.transaction().map_err(error)?;
        tx.execute_batch(
            "DELETE FROM articles; DELETE FROM documents; DELETE FROM links; DELETE FROM names;",
        )
        .map_err(error)?;
        if let Some(dir) = directory {
            for entry in fs::read_dir(dir).map_err(error)? {
                let path = entry.map_err(error)?.path();
                let Some(id) = markdown_id(&path) else {
                    continue;
                };
                let Some(body) = read_article(&path)? else {
                    continue;
                };
                index_article(&tx, id, &body)?;
            }
        }
        tx.commit().map_err(error)?;
        self.index_dirty = false;
        Ok(())
    }

    pub(crate) fn search(&mut self, query: &str) -> Result<Vec<String>, String> {
        self.ensure_index()?;
        let query = query.trim();
        let mut stmt = self
            .index
            .prepare(if query.is_empty() {
                "SELECT id FROM documents ORDER BY id"
            } else {
                "SELECT id FROM articles WHERE articles MATCH ?1 ORDER BY rank, id"
            })
            .map_err(error)?;
        if query.is_empty() {
            collect_ids(&mut stmt, [])
        } else {
            // Treat the search box as a literal FTS phrase, including quotes and operators.
            let phrase = format!("\"{}\"", query.replace('"', "\"\""));
            collect_ids(&mut stmt, [phrase])
        }
    }

    pub(crate) fn catalog(&mut self) -> Result<Vec<ArticleSummary>, String> {
        self.ensure_index()?;
        let mut stmt = self
            .index
            .prepare("SELECT summary FROM documents ORDER BY id")
            .map_err(error)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(error)?;
        rows.map(|row| serde_json::from_str(&row.map_err(error)?).map_err(error))
            .collect()
    }

    pub(crate) fn metadata_registry(&self) -> Result<(metadata::Registry, Option<String>), String> {
        self.verify_root()?;
        let path = self.root.join(metadata::FILE);
        let raw = crate::atlas::storage::read(&path, metadata::MAX_BYTES)?
            .map(|bytes| String::from_utf8(bytes).map_err(error))
            .transpose()?;
        let registry = match raw.as_deref() {
            Some(raw) => metadata::Registry::parse(raw)?,
            None => metadata::Registry::default(),
        };
        Ok((registry, raw))
    }

    pub(crate) fn metadata_index(&mut self) -> Result<metadata::Index, String> {
        self.ensure_index()?;
        let mut stmt = self
            .index
            .prepare("SELECT metadata FROM documents ORDER BY id")
            .map_err(error)?;
        let rows = stmt
            .query_map([], |row| row.get::<_, String>(0))
            .map_err(error)?;
        let articles = rows
            .map(|row| serde_json::from_str(&row.map_err(error)?).map_err(error))
            .collect::<Result<Vec<_>, String>>()?;
        let mut index = metadata::Index {
            articles,
            ..Default::default()
        };
        match self.metadata_registry() {
            Ok((registry, expected)) => {
                index.registry = registry;
                index.expected = expected;
            }
            Err(issue) => index.issue = Some(issue),
        }
        Ok(index)
    }

    pub(crate) fn edit_registry(
        &self,
        expected: Option<String>,
        edit: metadata::RegistryEdit,
    ) -> Result<(), String> {
        let _writer = self.begin_write()?;
        let (mut registry, raw) = self.metadata_registry()?;
        if raw != expected {
            return Err("Metadata registry changed on disk. Refresh and retry.".into());
        }
        registry.edit(edit)?;
        let path = self.root.join(metadata::FILE);
        let body = registry.serialize()?;
        write_atomic(&path, body.as_bytes(), raw.is_none(), || {
            self.verify_root()?;
            if self.metadata_registry()?.1 != expected {
                return Err("Metadata registry changed during save.".into());
            }
            Ok(())
        })
    }

    pub(crate) fn bulk_tags(
        &mut self,
        ids: Vec<String>,
        tag: &str,
        add: bool,
        expected_registry: Option<String>,
    ) -> Result<Outcome, String> {
        let _writer = self.begin_write()?;
        let (registry, raw) = self.metadata_registry()?;
        if raw != expected_registry {
            return Err("Metadata registry changed on disk. Refresh and retry.".into());
        }
        if add
            && !registry
                .tags
                .get(tag)
                .is_some_and(|t| !t.removed && t.redirect.is_none())
        {
            return Err("Choose an existing active tag.".into());
        }
        // Preflight all selected files before any mutation; then use the ordinary
        // per-article optimistic write. On I/O failure report the exact prefix saved.
        let mut plan = Vec::new();
        for id in ids.into_iter().collect::<BTreeSet<_>>() {
            let old = self.article(&id)?;
            let mut data = metadata::read(&old.body)?;
            let before = data.clone();
            if add {
                data.add_tag(&registry, tag)?;
            } else {
                data.remove_tag(&registry, tag);
            }
            if before == data {
                continue;
            }
            let path = self
                .article_dir(false)?
                .ok_or("Missing articles directory.")?
                .join(format!("{id}.md"));
            if fs::symlink_metadata(path)
                .map_err(error)?
                .permissions()
                .readonly()
            {
                return Err(format!("Article {id} is read-only. No tags changed."));
            }
            let body = metadata::write(&old.body, &data)?;
            plan.push((Article { id, body }, old.body));
        }
        let total = plan.len();
        let mut warning = None;
        for (i, (article, previous)) in plan.into_iter().enumerate() {
            match self.save_locked(article, Some(previous)) {
                Ok(outcome) => {
                    if outcome.index_warning.is_some() {
                        warning = outcome.index_warning;
                    }
                }
                Err(e) => {
                    self.invalidate();
                    return Ok(Outcome {message:format!("Bulk edit stopped after {i} of {total} changes: {e}. Refresh and retry the remaining selection."), index_warning:None});
                }
            }
        }
        Ok(Outcome {
            message: format!("Updated tags on {total} articles."),
            index_warning: warning,
        })
    }

    pub(crate) fn backlinks(&mut self, id: &str) -> Result<Vec<String>, String> {
        check_id(id)?;
        self.ensure_index()?;
        // Only consider keys uniquely owned by this article. Missing slugs
        // retain their legacy incoming links, unless an alias now owns them.
        let mut stmt = self
            .index
            .prepare(
                "WITH candidates(key) AS (
                SELECT key FROM names WHERE article=?1
                UNION ALL SELECT 'slug:'||?1
                UNION ALL SELECT 'name:'||?1
            )
            SELECT DISTINCT l.source FROM candidates c JOIN links l ON l.target=c.key
            WHERE l.source<>?1 AND NOT EXISTS
              (SELECT 1 FROM names n WHERE n.key=c.key AND n.article<>?1)
            ORDER BY l.source",
            )
            .map_err(error)?;
        collect_ids(&mut stmt, [id])
    }

    pub(crate) fn rename(
        &mut self,
        from: &str,
        to: &str,
        expected: String,
    ) -> Result<Outcome, String> {
        check_id(from)?;
        check_id(to)?;
        if from == to {
            return Err("Choose a different article slug.".into());
        }
        let _writer = self.begin_write()?;
        let result = self.rename_locked(from, to, expected);
        let mut outcome = result.inspect_err(|_| self.invalidate())?;
        outcome.index_warning = self
            .article(to)
            .and_then(|article| self.update_index(from, &article))
            .inspect_err(|_| self.invalidate())
            .err()
            .map(|e| format!("Article moved. Index needs refresh: {e}"));
        Ok(outcome)
    }

    fn rename_locked(&self, from: &str, to: &str, expected: String) -> Result<Outcome, String> {
        let dir = self.article_dir(false)?.ok_or("No articles directory.")?;
        let directory = directory_handle(&dir)?;
        let source = dir.join(format!("{from}.md"));
        let destination = dir.join(format!("{to}.md"));
        let previous = read_article(&source)?;
        check_expected(&previous, &Some(expected.clone()))?;
        if absent_or_metadata(&destination)?.is_some() {
            return Err("The destination slug already exists.".into());
        }
        // Carry old names in the authoritative Markdown, together with any
        // stable identity marker already used by Atlas and Chronology.
        let body = links::with_alias(&expected, from);
        if !links::has_alias(&body, from) {
            return Err("Close unfinished Markdown blocks before moving this article.".into());
        }
        let verify = || {
            self.verify_root()?;
            if directory_handle(&dir)? != directory {
                return Err("The articles directory changed while moving.".into());
            }
            check_expected(&read_article(&source)?, &Some(expected.clone()))
        };
        if fs::metadata(&source)
            .map_err(error)?
            .permissions()
            .readonly()
        {
            return Err("The source article is read-only.".into());
        }
        // Publish the destination without clobbering, then remove the original.
        // If the second operation fails, keep both files rather than lose data.
        write_atomic(&destination, body.as_bytes(), true, verify)?;
        finish_move(&dir, &source, &destination, &body, verify)?;
        let mut message = format!("Moved {from} to {to}; old links remain valid.");
        if let Err(e) = sync_directory(&dir) {
            message.push_str(&format!(" Check both names after restart: {e}"));
        }
        Ok(Outcome {
            message,
            index_warning: None,
        })
    }

    pub(crate) fn article(&self, id: &str) -> Result<Article, String> {
        check_id(id)?;
        let directory = self.article_dir(false)?;
        let body = match directory {
            Some(dir) => read_article(&dir.join(format!("{id}.md")))?,
            None => None,
        }
        .ok_or_else(|| format!("Article {id} is missing on disk."))?;
        Ok(Article {
            id: id.into(),
            body,
        })
    }

    // A successful index hit cannot detect an external copy. Verify identities
    // against Markdown without rebuilding the full-text index on each navigation.
    fn owner(&self, id: &str) -> Result<Option<String>, String> {
        Ok(self.owners(&BTreeSet::from([id]))?.remove(id))
    }

    // Recheck identities introduced by a draft in one pass before publishing.
    pub(crate) fn check_article_links(&self, ids: BTreeSet<&str>) -> Result<(), String> {
        if !ids.is_empty() && self.owners(&ids)?.len() != ids.len() {
            return Err("A linked article disappeared before save. Restore the Markdown or update the draft.".into());
        }
        Ok(())
    }

    fn owners(&self, ids: &BTreeSet<&str>) -> Result<BTreeMap<String, String>, String> {
        let mut owners = BTreeMap::new();
        if let Some(dir) = self.article_dir(false)? {
            for entry in fs::read_dir(dir).map_err(error)? {
                let path = entry.map_err(error)?.path();
                let Some(slug) = markdown_id(&path) else {
                    continue;
                };
                let Some(body) = read_article(&path)? else {
                    continue;
                };
                let markers = crate::atlas::article_ids(&body).collect::<Vec<_>>();
                for &id in &markers {
                    if ids.contains(id)
                        && (markers.len() != 1
                            || owners.insert(id.to_owned(), slug.to_owned()).is_some())
                    {
                        return Err("Multiple article markers match this atlas ID. Resolve duplicate Markdown identities.".into());
                    }
                }
            }
        }
        Ok(owners)
    }

    pub(crate) fn article_for_atlas_id(&self, id: &str) -> Result<String, String> {
        self.owner(id)?.ok_or_else(|| {
            "The linked article ID is missing. Check the Markdown identity marker.".into()
        })
    }

    pub(crate) fn save(
        &mut self,
        article: Article,
        expected: Option<String>,
    ) -> Result<Outcome, String> {
        let _writer = self.begin_write()?;
        let result = self.save_locked(article, expected);
        if result.is_err() {
            self.invalidate();
        }
        result
    }

    fn save_locked(
        &mut self,
        mut article: Article,
        expected: Option<String>,
    ) -> Result<Outcome, String> {
        check_id(&article.id)?;
        let dir = self
            .article_dir(true)?
            .expect("article directory was created");
        let directory = directory_handle(&dir)?;
        let path = dir.join(format!("{}.md", article.id));
        let previous = read_article(&path)?;
        check_expected(&previous, &expected)?;
        // A prose-only replacement from a client must not discard metadata.
        if let Some(old) = previous.as_deref() {
            if metadata::split(&article.body)?.0.is_none() {
                if let (Some(_), prose) = metadata::split(old)? {
                    article.body = format!("{}{}", &old[..old.len() - prose.len()], article.body);
                }
            }
        }
        let old_header = previous
            .as_deref()
            .and_then(|body| metadata::split(body).ok())
            .and_then(|(header, _)| header);
        let new_header = metadata::split(&article.body)?.0;
        if old_header != new_header {
            metadata::read(&article.body)?;
        }
        if let Some(stable) = previous.as_deref().and_then(crate::atlas::article_id) {
            if crate::atlas::article_id(&article.body) != Some(stable) {
                return Err(
                    "Keep the Loreforge article ID marker when editing this linked article.".into(),
                );
            }
        }
        let mut ids = crate::atlas::article_ids(&article.body);
        if let Some(id) = ids.next() {
            if ids.next().is_some() {
                return Err("Keep only one Loreforge ID marker per article.".into());
            }
            if previous.as_deref().and_then(crate::atlas::article_id) != Some(id)
                && self.owner(id)?.is_some()
            {
                return Err("Another article owns this atlas ID. Remove the copied marker.".into());
            }
        }
        drop(ids);
        // Preserve previous names for links authored by other clients as well.
        if let Some(previous) = previous.as_deref() {
            let old = ArticleSummary::from_markdown(&article.id, previous);
            let new = ArticleSummary::from_markdown(&article.id, &article.body);
            let title =
                (old.title != new.title && links::valid_target(&old.title)).then_some(old.title);
            let current: BTreeSet<_> = new.aliases.into_iter().collect();
            for alias in old
                .aliases
                .into_iter()
                .chain(title)
                .filter(|a| !current.contains(a))
            {
                article.body = links::with_alias(&article.body, &alias);
                if !links::has_alias(&article.body, &alias) {
                    return Err(
                        "Close unfinished Markdown blocks to preserve prior aliases.".into(),
                    );
                }
            }
        }
        let mut message = "Saved to Markdown.".to_owned();
        if previous.as_ref() != Some(&article.body) {
            write_atomic(&path, article.body.as_bytes(), previous.is_none(), || {
                self.verify_root()?;
                if directory_handle(&dir)? != directory {
                    return Err("The articles directory changed while saving.".into());
                }
                check_expected(&read_article(&path)?, &expected)
            })?;
            if let Err(e) = sync_directory(&dir) {
                message.push_str(&format!(" Could not confirm directory durability: {e}"));
            }
        }

        let index_warning = self
            .update_index(&article.id, &article)
            .err()
            .map(|e| format!("Markdown saved. Index needs refresh: {e}"));
        self.index_dirty |= index_warning.is_some();
        Ok(Outcome {
            message,
            index_warning,
        })
    }

    // Before destructive changes consult the authoritative headers, including
    // external edits that have not reached the disposable index.
    pub(crate) fn check_properties(
        &self,
        invalid: impl Fn(&serde_json::Value) -> bool,
    ) -> Result<(), String> {
        if let Some(dir) = self.article_dir(false)? {
            for entry in fs::read_dir(dir).map_err(error)? {
                let path = entry.map_err(error)?.path();
                let Some(id) = markdown_id(&path) else {
                    continue;
                };
                let Some(body) = read_article(&path)? else {
                    continue;
                };
                let data =
                    metadata::read(&body).map_err(|e| format!("Check metadata in {id}: {e}"))?;
                if metadata::properties(&data.properties).any(&invalid) {
                    return Err(format!("Update the linked property in article {id} before removing or changing this target."));
                }
            }
        }
        for (name, template) in self.metadata_registry()?.0.templates {
            if metadata::properties(&template.properties).any(&invalid) {
                return Err(format!(
                    "Update the linked property in template {name} first."
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn validate_articles(&self) -> Result<(), String> {
        let mut identities = BTreeSet::new();
        if let Some(dir) = self.article_dir(false)? {
            for entry in fs::read_dir(dir).map_err(error)? {
                let path = entry.map_err(error)?.path();
                if path
                    .extension()
                    .is_some_and(|ext| ext.eq_ignore_ascii_case("md"))
                {
                    if markdown_id(&path).is_none() {
                        return Err(format!(
                            "Use a portable article filename: {}",
                            path.display()
                        ));
                    }
                    let body =
                        read_article(&path)?.ok_or("Article disappeared during validation.")?;
                    metadata::read(&body)
                        .map_err(|e| format!("Invalid metadata in {}: {e}", path.display()))?;
                    let mut markers = crate::atlas::article_ids(&body);
                    if let Some(id) = markers.next() {
                        if markers.next().is_some() || !identities.insert(id.to_owned()) {
                            return Err(format!(
                                "Resolve duplicate Markdown identities in {} before syncing.",
                                path.display()
                            ));
                        }
                    }
                }
            }
        }
        Ok(())
    }

    fn update_index(&mut self, previous_id: &str, article: &Article) -> Result<(), String> {
        self.verify_root()?;
        if self.index_dirty {
            // The atomic write has already committed, so the rebuild includes this article.
            return self.refresh();
        }
        let tx = self.index.transaction().map_err(error)?;
        tx.execute(
            "DELETE FROM articles WHERE rowid=(SELECT rowid FROM documents WHERE id=?1)",
            [previous_id],
        )
        .map_err(error)?;
        tx.execute("DELETE FROM documents WHERE id=?1", [previous_id])
            .map_err(error)?;
        tx.execute("DELETE FROM links WHERE source=?1", [previous_id])
            .map_err(error)?;
        tx.execute("DELETE FROM names WHERE article=?1", [previous_id])
            .map_err(error)?;
        index_article(&tx, &article.id, &article.body)?;
        tx.commit().map_err(error)
    }

    fn ensure_index(&mut self) -> Result<(), String> {
        self.verify_root()?;
        if self.index_dirty {
            self.refresh()?;
        }
        Ok(())
    }

    fn article_dir(&self, create: bool) -> Result<Option<PathBuf>, String> {
        self.verify_root()?;
        let dir = self.root.join("articles");
        match absent_or_metadata(&dir)? {
            Some(metadata) if metadata.is_dir() => {
                directory_handle(&dir)?;
                Ok(Some(dir))
            }
            Some(_) => Err("The workspace articles path must be a real directory.".into()),
            None if create => {
                fs::create_dir(&dir).map_err(error)?;
                Ok(Some(dir))
            }
            None => Ok(None),
        }
    }
}

fn collect_ids(
    stmt: &mut rusqlite::Statement<'_>,
    params: impl rusqlite::Params,
) -> Result<Vec<String>, String> {
    stmt.query_map(params, |row| row.get(0))
        .map_err(error)?
        .collect::<Result<_, _>>()
        .map_err(error)
}

fn index_article(tx: &Transaction<'_>, id: &str, body: &str) -> Result<(), String> {
    let article = ArticleSummary::from_markdown(id, body);
    let mut insert = tx
        .prepare_cached("INSERT OR IGNORE INTO names(key,article) VALUES (?1,?2)")
        .map_err(error)?;
    for key in article.keys() {
        insert.execute(params![key, id]).map_err(error)?;
    }
    let summary = serde_json::to_string(&article).map_err(error)?;
    let entry = metadata::Entry::from_body(id, body);
    let metadata = serde_json::to_string(&entry).map_err(error)?;
    tx.prepare_cached("INSERT INTO documents(id,atlas_id,summary,metadata) VALUES (?1,?2,?3,?4)")
        .map_err(error)?
        .execute(params![id, article.stable, summary, metadata])
        .map_err(error)?;
    tx.prepare_cached("INSERT INTO articles(rowid, id, body) VALUES (last_insert_rowid(), ?1, ?2)")
        .map_err(error)?
        .execute(params![
            id,
            metadata::split(body).map_or(body, |(_, prose)| prose)
        ])
        .map_err(error)?;
    let mut statement = tx
        .prepare_cached("INSERT OR IGNORE INTO links(source, target) VALUES (?1, ?2)")
        .map_err(error)?;
    let mut targets = markdown::targets(body);
    if let Some(data) = entry.data {
        targets.extend(data.article_targets());
    }
    for target in targets {
        statement
            .execute(params![id, links::lookup_key(&target)])
            .map_err(error)?;
    }
    Ok(())
}

fn markdown_id(path: &Path) -> Option<&str> {
    let id = path.file_stem()?.to_str()?;
    (path.extension()?.to_str()? == "md" && valid_id(id)).then_some(id)
}

pub(crate) fn check_id(id: &str) -> Result<(), String> {
    valid_id(id)
        .then_some(())
        .ok_or_else(|| "Use a portable lowercase slug with letters, numbers, hyphens or underscores (up to 100 characters).".into())
}

fn read_article(path: &Path) -> Result<Option<String>, String> {
    match absent_or_metadata(path)? {
        Some(meta) if meta.is_file() => {
            let mut options = fs::OpenOptions::new();
            options.read(true);
            #[cfg(unix)]
            {
                use std::os::unix::fs::OpenOptionsExt;
                options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
            }
            let mut file = options.open(path).map_err(error)?;
            let metadata = file.metadata().map_err(error)?;
            if !metadata.is_file() {
                return Err("Expected a regular article file.".into());
            }
            #[cfg(unix)]
            {
                use std::os::unix::fs::MetadataExt;
                if metadata.nlink() != 1 {
                    return Err("Hard-linked articles require manual review.".into());
                }
            }
            let mut body = String::new();
            file.read_to_string(&mut body)
                .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
            Ok(Some(body))
        }
        Some(_) => Err(format!(
            "Article must be a regular file: {}",
            path.display()
        )),
        None => Ok(None),
    }
}

pub(crate) fn directory_handle(path: &Path) -> Result<Handle, String> {
    if !absent_or_metadata(path)?.is_some_and(|m| m.is_dir())
        || fs::canonicalize(path).map_err(error)? != path
    {
        return Err("Workspace directories must exist at their original, non-linked paths.".into());
    }
    Handle::from_path(path).map_err(error)
}

pub(crate) fn absent_or_metadata(path: &Path) -> Result<Option<Metadata>, String> {
    match fs::symlink_metadata(path) {
        Ok(meta) => {
            #[cfg(windows)]
            {
                use std::os::windows::fs::MetadataExt;
                if meta.file_attributes() & 0x400 != 0 {
                    return Err("Workspace reparse points are unsupported.".into());
                }
            }
            Ok(Some(meta))
        }
        Err(e) if e.kind() == ErrorKind::NotFound => Ok(None),
        Err(e) => Err(error(e)),
    }
}

fn check_expected(previous: &Option<String>, expected: &Option<String>) -> Result<(), String> {
    if previous == expected {
        Ok(())
    } else {
        Err("Conflict: the Markdown changed on disk. Keep the draft under a new slug or copy it before reopening the article.".into())
    }
}

// Keep the old name until the published copy has survived a directory
// barrier and both files are still the ones we intended to move.
fn finish_move(
    dir: &Path,
    source: &Path,
    destination: &Path,
    body: &str,
    verify_source: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let remove = || {
        sync_directory(dir)?;
        if read_article(destination)?.as_deref() != Some(body) {
            return Err("The destination changed during the move.".to_owned());
        }
        verify_source()?;
        fs::remove_file(source).map_err(error)
    };
    remove().map_err(|e| format!("Original retained. Review both files before continuing: {e}"))
}

fn sync_directory(dir: &Path) -> Result<(), String> {
    // Opening a directory for sync is not portable to Windows.
    #[cfg(unix)]
    {
        fs::File::open(dir)
            .and_then(|file| file.sync_all())
            .map_err(error)
    }
    #[cfg(not(unix))]
    {
        let _ = dir;
        Ok(())
    }
}

pub(crate) fn write_atomic(
    path: &Path,
    contents: &[u8],
    new: bool,
    verify: impl FnOnce() -> Result<(), String>,
) -> Result<(), String> {
    let directory = path.parent().ok_or("Invalid save path.")?;
    let mut temp = tempfile::NamedTempFile::new_in(directory).map_err(error)?;
    if !new {
        if let Some(meta) = absent_or_metadata(path)? {
            if !meta.is_file() {
                return Err("Save destination must be a regular file.".into());
            }
            if meta.permissions().readonly() {
                return Err("Save destination is read-only.".into());
            }
            temp.as_file()
                .set_permissions(meta.permissions())
                .map_err(error)?;
        }
    }
    temp.write_all(contents).map_err(error)?;
    temp.as_file().sync_all().map_err(error)?;
    verify()?;
    if new {
        temp.persist_noclobber(path).map_err(error)?;
    } else {
        temp.persist(path).map_err(error)?;
    }
    Ok(())
}

pub(crate) fn error(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[cfg(test)]
mod publication_tests {
    use super::*;

    #[test]
    fn interrupted_publish_does_not_replace_an_external_edit() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("article.md");
        fs::write(&file, "original").unwrap();
        let result = write_atomic(&file, b"candidate", false, || {
            fs::write(&file, "external").unwrap();
            check_expected(&read_article(&file)?, &Some("original".into()))
        });
        assert!(result.is_err());
        assert_eq!(fs::read_to_string(&file).unwrap(), "external");
        assert_eq!(fs::read_dir(dir.path()).unwrap().count(), 1);
    }

    #[test]
    fn changed_or_missing_destination_preserves_the_only_original() {
        let dir = tempfile::tempdir().unwrap();
        let root = dir.path();
        let source = root.join("source.md");
        let dest = root.join("destination.md");
        fs::write(&source, "original").unwrap();
        let finish = || finish_move(root, &source, &dest, "copy", || Ok(()));
        assert!(finish().is_err());
        fs::write(&dest, "external").unwrap();
        assert!(finish().is_err());
        assert_eq!(fs::read_to_string(&source).unwrap(), "original");
        assert_eq!(fs::read_to_string(&dest).unwrap(), "external");
        fs::write(&dest, "copy").unwrap();
        finish().unwrap();
        assert!(!source.exists());
        assert_eq!(fs::read_to_string(&dest).unwrap(), "copy");
    }
}
