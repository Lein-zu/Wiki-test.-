use std::{collections::BTreeMap, fs, path::Path};

use serde::{Deserialize, Serialize};

use super::{
    Chronology, ChronologyAction, ChronologyEdit, ChronologyEngine, Collection, OpenChronology,
};
use crate::{
    atlas::{
        storage::{digest, new_id, read, subdir, Atlas},
        MapDoc,
    },
    store::{error, write_atomic, Store},
};

pub(crate) const FILE: &str = "chronology.loreforge.json";
pub(crate) const MAX_BYTES: usize = 16 * 1024 * 1024;
const JOURNAL_BYTES: usize = 34 * 1024 * 1024;
const HISTORY: usize = 12;

pub(crate) fn parse(bytes: &[u8]) -> Result<Chronology, String> {
    if bytes.len() > MAX_BYTES {
        return Err("Chronology exceeds 16 MiB.".into());
    }
    let doc = serde_json::from_slice(bytes).map_err(error)?;
    ChronologyEngine::new(&doc)?;
    Ok(doc)
}

fn serialize(doc: &Chronology) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(doc).map_err(error)?;
    if bytes.len() >= MAX_BYTES {
        // A compact v1 file can fit even when indentation alone exceeds the cap.
        bytes = serde_json::to_vec(doc).map_err(error)?;
    }
    if bytes.len() < MAX_BYTES {
        bytes.push(b'\n');
    }
    if bytes.len() > MAX_BYTES {
        return Err("Chronology exceeds 16 MiB.".into());
    }
    Ok(bytes)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    version: u32,
    base: Option<String>,
    token: String,
    current: Chronology,
    clean: bool,
    undo: Vec<Chronology>,
    redo: Vec<Chronology>,
}

struct Disk {
    revision: Option<String>,
    document: Result<Chronology, String>,
}

impl Disk {
    fn matches_revision(&self, revision: &Option<String>) -> bool {
        self.document.is_ok() && &self.revision == revision
    }
}

struct Snapshot {
    disk: Disk,
    journal: Option<Journal>,
    journal_revision: Option<String>,
}

impl Snapshot {
    fn token(&self) -> &str {
        self.journal
            .as_ref()
            .and(self.journal_revision.as_deref())
            .or(self.disk.revision.as_deref())
            .unwrap_or("empty")
    }

    fn conflict(&self) -> bool {
        self.journal
            .as_ref()
            .is_some_and(|j| !j.clean && !self.disk.matches_revision(&j.base))
    }

    fn check(&self, expected: &str) -> Result<(), String> {
        if self.token() != expected {
            return Err(
                "Chronology changed. Reopen the current revision before continuing.".into(),
            );
        }
        Ok(())
    }

    fn view(self) -> Result<OpenChronology, String> {
        let conflict = self.conflict();
        let token = self.token().to_owned();
        if let Some(j) = self.journal {
            return Ok(OpenChronology {
                document: j.current,
                token,
                conflict,
                dirty: !j.clean,
                can_undo: !j.undo.is_empty(),
                can_redo: !j.redo.is_empty(),
            });
        }
        Ok(OpenChronology {
            document: self.disk.document?,
            token,
            conflict: false,
            dirty: false,
            can_undo: false,
            can_redo: false,
        })
    }
}

pub(crate) struct ChronologyStore<'a> {
    pub store: &'a Store,
    pub data: &'a Path,
}

impl ChronologyStore<'_> {
    fn disk(&self) -> Result<Disk, String> {
        self.store.verify_root()?;
        Ok(match read(&self.store.root().join(FILE), MAX_BYTES) {
            Ok(Some(bytes)) => Disk {
                revision: Some(digest(&bytes)),
                document: parse(&bytes),
            },
            Ok(None) => Disk {
                revision: None,
                document: Ok(Chronology::default()),
            },
            Err(error) => Disk {
                revision: None,
                document: Err(format!("Cannot read the saved chronology: {error}")),
            },
        })
    }

    fn journal_name(&self) -> String {
        format!(
            "{}.json",
            digest(self.store.root().as_os_str().as_encoded_bytes())
        )
    }

    fn journal_bytes(&self) -> Result<Option<Vec<u8>>, String> {
        let Some(folder) = subdir(self.data, "chronology-drafts", false)? else {
            return Ok(None);
        };
        let bytes = read(&folder.path.join(self.journal_name()), JOURNAL_BYTES)?;
        folder.verify()?;
        Ok(bytes)
    }

    // The snapshot validated both documents. Recheck the exact bytes before
    // publishing, including undo/redo data and edits that reused a token.
    fn unchanged(&self, disk: &Option<String>, journal: &Option<String>) -> Result<bool, String> {
        self.store.verify_root()?;
        let current = self.journal_bytes()?.as_deref().map(digest);
        if &current != journal {
            return Ok(false);
        }
        let bytes = read(&self.store.root().join(FILE), MAX_BYTES)?;
        Ok(&bytes.as_deref().map(digest) == disk)
    }

    fn parse_journal(bytes: &[u8]) -> Result<Journal, String> {
        let journal: Journal = serde_json::from_slice(bytes).map_err(error)?;
        if journal.version != 1
            || !crate::atlas::stable_id(&journal.token)
            || journal.undo.len() > HISTORY
            || journal.redo.len() > HISTORY
        {
            return Err(
                "Invalid chronology recovery journal. Preserve it before making repairs.".into(),
            );
        }
        ChronologyEngine::new(&journal.current)?;
        Ok(journal)
    }

    fn snapshot(&self) -> Result<Snapshot, String> {
        let disk = self.disk()?;
        let bytes = self.journal_bytes()?;
        let journal_revision = bytes.as_deref().map(digest);
        let mut journal = bytes.as_deref().map(Self::parse_journal).transpose()?;
        if let Some(j) = &mut journal {
            if j.clean && !disk.matches_revision(&j.base) {
                // A clean history belongs to the exact bytes that were checkpointed.
                journal = None;
            } else if disk.document.as_ref().is_ok_and(|doc| *doc == j.current) {
                // A process can stop after replacing the portable file but before marking
                // the journal clean. Equality lets us recover that completed save.
                j.base.clone_from(&disk.revision);
                j.clean = true;
            } else if j.clean {
                return Err("Clean chronology history differs from its saved document.".into());
            }
        }
        Ok(Snapshot {
            disk,
            journal,
            journal_revision,
        })
    }

    pub(crate) fn open(&self) -> Result<OpenChronology, String> {
        self.snapshot()?.view()
    }

    pub(crate) fn check_map_change(
        &self,
        saved: &MapDoc,
        replacement: Option<&MapDoc>,
    ) -> Result<(), String> {
        if let Some(map) = replacement {
            let intact = saved.eras.iter().all(|era| {
                map.eras.iter().any(|next| {
                    next.id == era.id
                        && era
                            .layers
                            .iter()
                            .all(|l| next.layers.iter().any(|n| l.id == n.id))
                        && era.features.keys().all(|id| next.features.contains_key(id))
                })
            });
            if intact {
                return Ok(());
            }
        }
        let snapshot = self.snapshot()?;
        let disk = snapshot.disk.document?;
        let pending = snapshot.journal.as_ref().filter(|j| !j.clean);
        for doc in std::iter::once(&disk).chain(pending.map(|j| &j.current)) {
            let links = doc.events.iter().flat_map(|e| &e.atlas);
            let history = doc.geography.iter().map(|s| &s.target);
            for target in links.chain(history) {
                if target.exists_in(saved) && replacement.is_none_or(|map| !target.exists_in(map)) {
                    return Err("Remove or redirect the affected Timeline links and save chronology before removing this atlas target.".into());
                }
            }
        }
        self.store.check_properties(|p| {
            p["type"] == "atlas"
                && serde_json::from_value::<super::AtlasTarget>(p["value"].clone()).is_ok_and(
                    |target| {
                        target.exists_in(saved)
                            && replacement.is_none_or(|map| !target.exists_in(map))
                    },
                )
        })
    }

    fn check_new_links(&self, old: &Chronology, new: &Chronology) -> Result<(), String> {
        let events: BTreeMap<_, _> = old.events.iter().map(|e| (&e.id, e)).collect();
        let mut articles = std::collections::BTreeSet::new();
        let mut targets = std::collections::BTreeSet::new();
        for event in &new.events {
            let previous = events.get(&event.id);
            for id in &event.articles {
                if previous.is_none_or(|e| !e.articles.contains(id)) {
                    articles.insert(id.as_str());
                }
            }
            for target in &event.atlas {
                if previous.is_none_or(|e| !e.atlas.contains(target)) {
                    targets.insert(target);
                }
            }
        }
        let history: BTreeMap<_, _> = old.geography.iter().map(|s| (&s.id, &s.target)).collect();
        for state in &new.geography {
            if history.get(&state.id).copied() != Some(&state.target) {
                targets.insert(&state.target);
            }
        }
        self.store.check_article_links(articles)?;
        let atlas = Atlas {
            store: self.store,
            data: self.data,
        };
        let mut maps = BTreeMap::new();
        for target in targets {
            let entry = maps.entry(target.map_id());
            let map = match entry {
                std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                std::collections::btree_map::Entry::Vacant(e) => e.insert(
                    atlas
                        .disk(target.map_id())?
                        .ok_or("A linked atlas map disappeared before save.")?
                        .1,
                ),
            };
            if !target.exists_in(map) {
                return Err(
                    "A linked atlas target disappeared before save. Update the draft.".into(),
                );
            }
        }
        Ok(())
    }

    fn check_calendars(&self, old: &Chronology, new: &Chronology) -> Result<(), String> {
        if old
            .calendars
            .iter()
            .all(|calendar| new.calendars.contains(calendar))
        {
            return Ok(());
        }
        self.store.check_properties(|p| match p["type"].as_str() {
            Some("calendar") => {
                old.calendars.iter().any(|c| p["value"] == c.id)
                    && !new.calendars.iter().any(|c| p["value"] == c.id)
            }
            Some("date") => {
                crate::metadata::date_moment(&p["value"], &old.calendars).is_some()
                    && crate::metadata::date_moment(&p["value"], &new.calendars).is_none()
            }
            _ => false,
        })
    }

    pub(crate) fn validate_clean(&self) -> Result<(), String> {
        let view = self.open()?;
        if view.dirty {
            return Err(
                "Save or discard the chronology draft before committing or syncing.".into(),
            );
        }
        Ok(())
    }

    pub(crate) fn edit(
        &self,
        expected: &str,
        edit: ChronologyEdit,
    ) -> Result<OpenChronology, String> {
        let _lock = self.store.begin_write()?;
        let snapshot = self.snapshot()?;
        snapshot.check(expected)?;
        if snapshot.conflict() {
            return Err(
                "The saved chronology changed. Copy the recovered draft before discarding it."
                    .into(),
            );
        }
        let prior = snapshot.journal_revision.clone();
        let existing = snapshot.journal.is_some();
        let mut journal = match snapshot.journal {
            Some(j) => j,
            None => Journal {
                version: 1,
                base: snapshot.disk.revision.clone(),
                token: expected.to_owned(),
                current: snapshot.disk.document.clone()?,
                clean: true,
                undo: Vec::new(),
                redo: Vec::new(),
            },
        };
        let previous = journal.current.clone();
        self.apply(&mut journal.current, edit)?;
        if previous == journal.current {
            return Snapshot {
                disk: snapshot.disk,
                journal: existing.then_some(journal),
                journal_revision: prior,
            }
            .view();
        }
        ChronologyEngine::new(&journal.current)?;
        serialize(&journal.current)?;
        journal.undo.push(previous);
        journal.redo.clear();
        self.checkpoint(snapshot.disk, journal, prior)
    }

    pub(crate) fn action(
        &self,
        expected: &str,
        action: ChronologyAction,
    ) -> Result<OpenChronology, String> {
        let _lock = self.store.begin_write()?;
        let snapshot = self.snapshot()?;
        snapshot.check(expected)?;
        if action == ChronologyAction::Discard {
            // A malformed saved file does not justify deleting the user's only viewable copy.
            if snapshot.disk.document.is_err() {
                return Err(
                    "Repair the saved chronology before discarding its recovery draft.".into(),
                );
            }
            if snapshot.journal.is_some() {
                let folder = subdir(self.data, "chronology-drafts", false)?
                    .ok_or("The chronology draft disappeared.")?;
                if !self.unchanged(&snapshot.disk.revision, &snapshot.journal_revision)? {
                    return Err("Chronology changed before discard. Reopen it and retry.".into());
                }
                folder.verify()?;
                fs::remove_file(folder.path.join(self.journal_name())).map_err(error)?;
            }
            return Snapshot {
                journal: None,
                ..snapshot
            }
            .view();
        }
        if snapshot.conflict() {
            return Err(
                "The saved chronology changed. Copy the recovered draft before discarding it."
                    .into(),
            );
        }
        let prior = snapshot.journal_revision.clone();
        let Some(mut journal) = snapshot.journal else {
            return Snapshot {
                journal: None,
                ..snapshot
            }
            .view();
        };
        match action {
            ChronologyAction::Undo => {
                if let Some(previous) = journal.undo.pop() {
                    journal
                        .redo
                        .push(std::mem::replace(&mut journal.current, previous));
                }
            }
            ChronologyAction::Redo => {
                if let Some(next) = journal.redo.pop() {
                    journal
                        .undo
                        .push(std::mem::replace(&mut journal.current, next));
                }
            }
            ChronologyAction::Save => {
                if !journal.clean {
                    let prior_doc = snapshot.disk.document.as_ref().map_err(Clone::clone)?;
                    self.check_calendars(prior_doc, &journal.current)?;
                    self.check_new_links(prior_doc, &journal.current)?;
                    let bytes = serialize(&journal.current)?;
                    let path = self.store.root().join(FILE);
                    write_atomic(&path, &bytes, snapshot.disk.revision.is_none(), || {
                        if self.unchanged(&snapshot.disk.revision, &prior)? {
                            Ok(())
                        } else {
                            Err(
                                "The chronology changed during save. The draft remains available."
                                    .into(),
                            )
                        }
                    })?;
                    let revision = Some(digest(&bytes));
                    journal.base.clone_from(&revision);
                    let saved = Disk {
                        revision,
                        document: Ok(journal.current.clone()),
                    };
                    // The previous journal still contains the current document if this
                    // checkpoint is interrupted after the authoritative replacement.
                    return self.checkpoint(saved, journal, prior).map_err(|e| {
                        format!("Chronology was saved, but the recovery checkpoint failed: {e}")
                    });
                }
            }
            ChronologyAction::Discard => unreachable!(),
        }
        ChronologyEngine::new(&journal.current)?;
        if snapshot.disk.document.as_ref() != Ok(&journal.current) {
            serialize(&journal.current)?;
        }
        self.checkpoint(snapshot.disk, journal, prior)
    }

    fn checkpoint(
        &self,
        disk: Disk,
        mut journal: Journal,
        previous: Option<String>,
    ) -> Result<OpenChronology, String> {
        journal.clean = disk
            .document
            .as_ref()
            .is_ok_and(|doc| *doc == journal.current);
        if journal.clean {
            journal.base.clone_from(&disk.revision);
        }
        journal.token = new_id();
        while journal.undo.len() + journal.redo.len() > HISTORY {
            trim(&mut journal);
        }
        let bytes = loop {
            let bytes = serde_json::to_vec(&journal).map_err(error)?;
            if bytes.len() <= JOURNAL_BYTES {
                break bytes;
            }
            if !trim(&mut journal) {
                return Err("Chronology recovery data exceeds the journal limit.".into());
            }
        };
        let folder = subdir(self.data, "chronology-drafts", true)?
            .ok_or("Cannot create chronology recovery directory.")?;
        let path = folder.path.join(self.journal_name());
        write_atomic(&path, &bytes, previous.is_none(), || {
            folder.verify()?;
            if self.unchanged(&disk.revision, &previous)? {
                Ok(())
            } else {
                Err("The chronology journal changed during the edit. Reopen it and retry.".into())
            }
        })?;
        Snapshot {
            disk,
            journal_revision: Some(digest(&bytes)),
            journal: Some(journal),
        }
        .view()
    }

    fn apply(&self, doc: &mut Chronology, edit: ChronologyEdit) -> Result<(), String> {
        match edit {
            ChronologyEdit::Event { mut event } => {
                if event.id.is_empty() {
                    event.id = new_id();
                }
                let previous = doc.events.iter().find(|e| e.id == event.id);
                for article in &event.articles {
                    if previous.is_none_or(|e| !e.articles.contains(article)) {
                        self.store.article_for_atlas_id(article)?;
                    }
                }
                let atlas = Atlas {
                    store: self.store,
                    data: self.data,
                };
                let mut maps = BTreeMap::<&str, MapDoc>::new();
                for target in &event.atlas {
                    if previous.is_some_and(|e| e.atlas.contains(target)) {
                        continue;
                    }
                    let id = target.map_id();
                    let map = match maps.entry(id) {
                        std::collections::btree_map::Entry::Occupied(e) => e.into_mut(),
                        std::collections::btree_map::Entry::Vacant(e) => {
                            e.insert(atlas.disk(id)?.ok_or("Save the linked atlas map first.")?.1)
                        }
                    };
                    if !target.exists_in(map) {
                        return Err("The linked atlas feature, layer or era is missing.".into());
                    }
                }
                upsert(&mut doc.events, *event, |row| &row.id);
            }
            ChronologyEdit::Calendar { calendar } => {
                upsert(&mut doc.calendars, calendar, |row| &row.id)
            }
            ChronologyEdit::Category { category } => {
                upsert(&mut doc.categories, category, |row| &row.id)
            }
            ChronologyEdit::Geography { mut state } => {
                if state.id.is_empty() {
                    state.id = new_id();
                }
                if doc
                    .geography
                    .iter()
                    .find(|row| row.id == state.id)
                    .is_none_or(|row| row.target != state.target)
                {
                    let atlas = Atlas {
                        store: self.store,
                        data: self.data,
                    };
                    let map = atlas
                        .disk(state.target.map_id())?
                        .ok_or("Save the historical atlas map first.")?
                        .1;
                    if !state.target.exists_in(&map) {
                        return Err("The historical atlas feature, layer or era is missing.".into());
                    }
                }
                upsert(&mut doc.geography, *state, |row| &row.id);
            }
            ChronologyEdit::Remove { collection, id } => match collection {
                Collection::Event => {
                    if doc.events.iter().any(|e| {
                        e.id != id
                            && (e.parent.as_ref() == Some(&id)
                                || e.relations.iter().any(|r| r.event == id))
                    }) || doc.geography.iter().any(|s| s.events.contains(&id))
                    {
                        return Err("Remove links to this event before deleting it.".into());
                    }
                    doc.events.retain(|row| row.id != id);
                }
                Collection::Calendar => doc.calendars.retain(|row| row.id != id),
                Collection::Category => doc.categories.retain(|row| row.id != id),
                Collection::Geography => doc.geography.retain(|row| row.id != id),
            },
        }
        Ok(())
    }
}

fn trim(journal: &mut Journal) -> bool {
    if journal.undo.is_empty() && journal.redo.is_empty() {
        return false;
    }
    if journal.undo.len() >= journal.redo.len() {
        journal.undo.remove(0);
    } else {
        journal.redo.remove(0);
    }
    true
}

fn upsert<T>(rows: &mut Vec<T>, value: T, id: impl Fn(&T) -> &str) {
    if let Some(existing) = rows.iter_mut().find(|row| id(row) == id(&value)) {
        *existing = value;
    } else {
        rows.push(value);
    }
}
