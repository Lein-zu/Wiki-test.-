mod session;
pub(crate) use session::{Plan, VertexSession};
use std::{
    collections::{BTreeMap, BTreeSet},
    fs::{self, File, OpenOptions},
    io::{Read, Write},
    path::{Path, PathBuf},
};

use same_file::Handle;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

use super::{
    document::{Catalog, Document},
    raster, stable_id,
    vector::LIMIT,
    DraftAction, Edit, FeatureLink, MapDoc, MapSummary, OpenMap, Raster, MAX_AXIS, MAX_MAP_BYTES,
    TILE,
};
use crate::store::{absent_or_metadata, directory_handle, error, write_atomic, Store};

const MAX_JOURNAL: usize = 16 * 1024 * 1024;
const HISTORY: usize = 12;
pub(crate) const ATLAS: &str = "atlas";
const MAPS: &str = "maps";
const ASSETS: &str = "assets";
const MANIFEST: &str = "raster.json";

pub(crate) fn new_id() -> String {
    uuid::Uuid::new_v4().simple().to_string()
}

pub(crate) fn digest(bytes: &[u8]) -> String {
    hex_digest(&Sha256::digest(bytes))
}
fn hex_digest(bytes: &[u8]) -> String {
    const HEX: &[u8] = b"0123456789abcdef";
    bytes
        .iter()
        .flat_map(|b| {
            [
                HEX[(b >> 4) as usize] as char,
                HEX[(b & 15) as usize] as char,
            ]
        })
        .collect()
}

fn id_ok(id: &str) -> Result<(), String> {
    stable_id(id)
        .then_some(())
        .ok_or_else(|| "Invalid atlas identifier.".into())
}

pub(crate) fn build_asset(
    source: impl Read + std::io::Seek,
    root: &Path,
) -> Result<Raster, String> {
    let dimensions = raster::import(source, root)?;
    let manifest = serde_json::to_vec_pretty(&dimensions).map_err(error)?;
    let mut file = File::create_new(root.join(MANIFEST)).map_err(error)?;
    file.write_all(&manifest).map_err(error)?;
    file.sync_all().map_err(error)?;
    Ok(dimensions)
}

pub(crate) fn parse_map(bytes: &[u8], id: &str) -> Result<MapDoc, String> {
    if bytes.len() > MAX_MAP_BYTES {
        return Err("Atlas metadata exceeds 4 MiB.".into());
    }
    let map: MapDoc = serde_json::from_slice(bytes).map_err(error)?;
    if map.id != id {
        return Err("Map ID differs from its filename.".into());
    }
    map.validate()?;
    Ok(map)
}

fn map_bytes(map: &MapDoc) -> Result<Vec<u8>, String> {
    let mut bytes = serde_json::to_vec_pretty(map).map_err(error)?;
    if bytes.len() >= MAX_MAP_BYTES {
        return Err("Atlas metadata exceeds 4 MiB.".into());
    }
    bytes.push(b'\n');
    Ok(bytes)
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Journal {
    version: u32,
    base: String,
    token: String,
    current: MapDoc,
    #[serde(default)]
    clean: bool,
    undo: Vec<MapDoc>,
    redo: Vec<MapDoc>,
}

impl Journal {
    // Persist the clean flag even when undo/redo lands on the saved map.
    // Otherwise a subsequent disk change resurrects an obsolete draft.
    fn checkpoint_against(&mut self, disk: &Option<(String, MapDoc)>) {
        self.clean = false;
        if let Some((revision, saved)) = disk {
            if *saved == self.current {
                self.base.clone_from(revision);
                self.clean = true;
            }
        }
    }
}

struct Snapshot {
    disk: Option<(String, MapDoc)>,
    journal: Option<Journal>,
}

impl Snapshot {
    fn token(&self) -> Result<&str, String> {
        self.journal
            .as_ref()
            .map(|j| j.token.as_str())
            .or_else(|| self.disk.as_ref().map(|d| d.0.as_str()))
            .ok_or_else(|| "Map no longer exists.".into())
    }

    fn conflict(&self) -> bool {
        self.journal.as_ref().is_some_and(|draft| {
            !draft.clean && self.disk.as_ref().is_none_or(|disk| disk.0 != draft.base)
        })
    }

    fn view(self) -> Result<OpenMap, String> {
        let conflict = self.conflict();
        if let Some(journal) = self.journal {
            return Ok(OpenMap {
                dirty: !journal.clean,
                conflict,
                map: journal.current,
                token: journal.token,
                can_undo: !journal.undo.is_empty(),
                can_redo: !journal.redo.is_empty(),
            });
        }
        let (token, map) = self.disk.ok_or("Map no longer exists.")?;
        Ok(OpenMap {
            map,
            token,
            dirty: false,
            conflict: false,
            can_undo: false,
            can_redo: false,
        })
    }
}

pub(crate) struct CheckedDir {
    pub(crate) path: PathBuf,
    identity: Handle,
}

impl CheckedDir {
    pub(crate) fn verify(&self) -> Result<(), String> {
        if directory_handle(&self.path)? != self.identity {
            return Err("An atlas directory changed while it was in use.".into());
        }
        Ok(())
    }
}

pub(crate) fn subdir(
    parent: &Path,
    name: &str,
    create: bool,
) -> Result<Option<CheckedDir>, String> {
    let path = parent.join(name);
    if absent_or_metadata(&path)?.is_none() {
        if !create {
            return Ok(None);
        }
        fs::create_dir(&path).map_err(error)?;
    }
    let identity = directory_handle(&path)?;
    Ok(Some(CheckedDir { path, identity }))
}

pub(crate) fn open_regular(path: &Path, max: u64) -> Result<Option<File>, String> {
    let Some(metadata) = absent_or_metadata(path)? else {
        return Ok(None);
    };
    if !metadata.is_file() {
        return Err("Atlas files must be regular files.".into());
    }
    let mut options = OpenOptions::new();
    options.read(true);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.custom_flags(libc::O_NOFOLLOW | libc::O_NONBLOCK);
    }
    let file = options.open(path).map_err(error)?;
    let info = file.metadata().map_err(error)?;
    if !info.is_file() || info.len() > max {
        return Err("Invalid atlas file type or size.".into());
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::MetadataExt;
        if info.nlink() != 1 {
            return Err("Hard-linked atlas files require manual review.".into());
        }
    }
    Ok(Some(file))
}

pub(crate) fn read(path: &Path, max: usize) -> Result<Option<Vec<u8>>, String> {
    let Some(file) = open_regular(path, max as u64)? else {
        return Ok(None);
    };
    let mut bytes = Vec::new();
    file.take(max as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(error)?;
    if bytes.len() > max {
        return Err("Atlas file exceeds its size limit.".into());
    }
    Ok(Some(bytes))
}

pub(crate) struct Atlas<'a> {
    pub store: &'a Store,
    pub data: &'a Path,
}

impl Atlas<'_> {
    pub(crate) fn chronology(&self) -> crate::chronology::storage::ChronologyStore<'_> {
        crate::chronology::storage::ChronologyStore {
            store: self.store,
            data: self.data,
        }
    }

    fn root(&self, create: bool) -> Result<Option<CheckedDir>, String> {
        self.store.verify_root()?;
        subdir(self.store.root(), ATLAS, create)
    }

    pub(crate) fn folder(&self, name: &str, create: bool) -> Result<Option<CheckedDir>, String> {
        let Some(root) = self.root(create)? else {
            return Ok(None);
        };
        subdir(&root.path, name, create)
    }

    fn journals(&self, create: bool) -> Result<Option<CheckedDir>, String> {
        self.store.verify_root()?;
        let Some(root) = subdir(self.data, "atlas-recovery", create)? else {
            return Ok(None);
        };
        let key = digest(self.store.root().as_os_str().as_encoded_bytes());
        subdir(&root.path, &key, create)
    }

    pub(crate) fn raw_map(&self, id: &str) -> Result<Option<Vec<u8>>, String> {
        id_ok(id)?;
        let Some(dir) = self.folder(MAPS, false)? else {
            return Ok(None);
        };
        let raw = read(&dir.path.join(format!("{id}.json")), LIMIT)?;
        dir.verify()?;
        Ok(raw)
    }
    pub(crate) fn catalog(&self, id: &str) -> Result<Option<(String, Catalog)>, String> {
        self.raw_map(id)?
            .map(|b| Ok((digest(&b), Document::parse(&b, id)?.catalog())))
            .transpose()
    }
    pub(crate) fn disk(&self, id: &str) -> Result<Option<(String, MapDoc)>, String> {
        id_ok(id)?;
        let Some(dir) = self.folder(MAPS, false)? else {
            return Ok(None);
        };
        let Some(bytes) = read(&dir.path.join(format!("{id}.json")), MAX_MAP_BYTES)? else {
            return Ok(None);
        };
        dir.verify()?;
        Ok(Some((digest(&bytes), parse_map(&bytes, id)?)))
    }

    fn journal(&self, id: &str) -> Result<Option<Journal>, String> {
        id_ok(id)?;
        let Some(dir) = self.journals(false)? else {
            return Ok(None);
        };
        let Some(bytes) = read(&dir.path.join(format!("{id}.json")), MAX_JOURNAL)? else {
            return Ok(None);
        };
        dir.verify()?;
        let draft: Journal = serde_json::from_slice(&bytes).map_err(error)?;
        if draft.version != 1
            || !stable_id(&draft.token)
            || draft.base.len() != 64
            || draft.undo.len() + draft.redo.len() > HISTORY
        {
            return Err("Unsupported atlas recovery journal.".into());
        }
        for map in std::iter::once(&draft.current)
            .chain(&draft.undo)
            .chain(&draft.redo)
        {
            if map.id != id
                || map.asset != draft.current.asset
                || map.raster != draft.current.raster
            {
                return Err("Atlas recovery journal has inconsistent map IDs or rasters.".into());
            }
            map.validate()?;
        }
        Ok(Some(draft))
    }

    fn snapshot(&self, id: &str) -> Result<Snapshot, String> {
        let journal = self.journal(id)?;
        // A valid journal remains recoverable after someone damaged the saved file.
        let disk = match self.disk(id) {
            Err(_) if journal.as_ref().is_some_and(|j| !j.clean) => None,
            result => result?,
        };
        let journal = journal.and_then(|mut draft| {
            if let Some((revision, saved)) = &disk {
                if draft.clean && *revision != draft.base {
                    // Even a whitespace-only external rewrite invalidates the old token.
                    return None;
                }
                if saved == &draft.current {
                    // A file publish can complete before the clean journal checkpoint.
                    draft.clean = true;
                    draft.base.clone_from(revision);
                    return Some(draft);
                }
            }
            // Clean history belongs to its original base only.
            (!draft.clean).then_some(draft)
        });
        Ok(Snapshot { disk, journal })
    }

    pub(crate) fn maps(&self) -> Result<Vec<MapSummary>, String> {
        let ids = |folder: Option<CheckedDir>| -> Result<BTreeSet<String>, String> {
            let mut ids = BTreeSet::new();
            if let Some(dir) = folder {
                for item in fs::read_dir(&dir.path).map_err(error)? {
                    let item = item.map_err(error)?;
                    if let Some(id) = item
                        .file_name()
                        .to_str()
                        .and_then(|s| s.strip_suffix(".json"))
                        .filter(|id| stable_id(id))
                    {
                        ids.insert(id.to_owned());
                    }
                }
            }
            Ok(ids)
        };
        let disk = ids(self.folder(MAPS, false)?)?;
        let mut recovery = ids(self.journals(false)?)?;
        let recovered = self.recoveries()?;
        recovery.extend(recovered.iter().cloned());
        let mut maps = Vec::new();
        for id in disk.union(&recovery) {
            if recovered.contains(id) {
                let s = self.resume(id)?;
                maps.push(MapSummary {
                    vector: true,
                    id: id.clone(),
                    title: s.doc.title,
                    recovery: s.state.current != s.state.saved,
                    saved: disk.contains(id),
                });
                continue;
            }

            if let Ok(Some(bytes)) = self.raw_map(id) {
                if super::document::version(&bytes) == Ok(2) {
                    let doc = Document::parse(&bytes, id)?;
                    maps.push(MapSummary {
                        id: id.clone(),
                        title: doc.catalog().title,
                        vector: true,
                        recovery: false,
                        saved: true,
                    });
                    continue;
                }
            }
            let snapshot = self.snapshot(id)?;
            // Clean history may outlive a local deletion or a fast-forward.
            if snapshot.disk.is_none() && snapshot.journal.is_none() {
                continue;
            }
            let saved = disk.contains(id);
            let view = snapshot.view()?;
            maps.push(MapSummary {
                vector: false,
                id: id.clone(),
                title: view.map.title,
                recovery: view.dirty,
                saved,
            });
        }
        maps.sort_by(|a, b| {
            a.title
                .to_lowercase()
                .cmp(&b.title.to_lowercase())
                .then(a.id.cmp(&b.id))
        });
        Ok(maps)
    }

    pub(crate) fn open(&self, id: &str) -> Result<OpenMap, String> {
        self.snapshot(id)?.view()
    }

    pub(crate) fn edit(&self, id: &str, expected: &str, edit: Edit) -> Result<OpenMap, String> {
        let _guard = self.store.begin_write()?;
        let snapshot = self.snapshot(id)?;
        check_token(&snapshot, expected)?;
        let mut journal = match snapshot.journal {
            Some(journal) => journal,
            None => {
                let (base, current) = snapshot.disk.clone().ok_or("Map no longer exists.")?;
                Journal {
                    version: 1,
                    base,
                    token: new_id(),
                    current,
                    clean: false,
                    undo: Vec::new(),
                    redo: Vec::new(),
                }
            }
        };
        if let Edit::PutFeature { era, id, feature } = &edit {
            let previous = journal
                .current
                .eras
                .iter()
                .find(|e| &e.id == era)
                .and_then(|e| e.features.get(id.as_ref()?))
                .and_then(|f| f.article.as_ref());
            if let Some(link) = feature
                .article
                .as_ref()
                .filter(|link| Some(*link) != previous)
            {
                id_ok(link)?;
                self.store.article_for_atlas_id(link)?;
            }
        }
        let next = journal.current.apply(edit)?;
        map_bytes(&next)?;
        if next != journal.current {
            journal
                .undo
                .push(std::mem::replace(&mut journal.current, next));
            journal.redo.clear();
            journal.checkpoint_against(&snapshot.disk);
            self.write_journal(id, &mut journal)?;
            return Snapshot {
                disk: snapshot.disk,
                journal: Some(journal),
            }
            .view();
        }
        self.open(id)
    }

    pub(crate) fn action(
        &self,
        id: &str,
        expected: &str,
        action: DraftAction,
    ) -> Result<Option<OpenMap>, String> {
        let _guard = self.store.begin_write()?;
        let snapshot = self.snapshot(id)?;
        check_token(&snapshot, expected)?;
        let conflict = snapshot.conflict();
        let Some(mut journal) = snapshot.journal else {
            return snapshot.view().map(Some);
        };
        match action {
            DraftAction::Undo | DraftAction::Redo => {
                let (source, target) = if matches!(action, DraftAction::Undo) {
                    (&mut journal.undo, &mut journal.redo)
                } else {
                    (&mut journal.redo, &mut journal.undo)
                };
                if let Some(map) = source.pop() {
                    target.push(std::mem::replace(&mut journal.current, map));
                    journal.checkpoint_against(&snapshot.disk);
                    self.write_journal(id, &mut journal)?;
                    return Snapshot {
                        disk: snapshot.disk,
                        journal: Some(journal),
                    }
                    .view()
                    .map(Some);
                }
            }
            DraftAction::Save => {
                if conflict {
                    return Err(
                        "The saved map changed. Save a recovery copy or discard the draft.".into(),
                    );
                }
                if !journal.clean {
                    let (_, saved) = snapshot.disk.as_ref().ok_or("Map no longer exists.")?;
                    self.chronology()
                        .check_map_change(&saved.into(), Some(&(&journal.current).into()))?;
                    let mut added = BTreeSet::new();
                    for era in &journal.current.eras {
                        let prior = saved.eras.iter().find(|old| old.id == era.id);
                        for (key, feature) in &era.features {
                            if let Some(article) = feature.article.as_deref() {
                                if prior
                                    .and_then(|old| old.features.get(key))
                                    .and_then(|f| f.article.as_deref())
                                    != Some(article)
                                {
                                    added.insert(article);
                                }
                            }
                        }
                    }
                    self.store.check_article_links(added)?;
                    self.write_map(&journal.current, Some(&journal.base))?;
                    journal.clean = true;
                    journal.base = digest(&map_bytes(&journal.current)?);
                    self.write_journal(id, &mut journal).map_err(|e| {
                        format!("Atlas saved. Could not checkpoint undo history: {e}")
                    })?;
                }
            }
            DraftAction::SaveCopy => {
                journal.current.id = new_id();
                let mut title = format!("Recovery · {}", journal.current.title);
                while title.len() > 200 {
                    title.pop();
                }
                journal.current.title = title;
                self.write_map(&journal.current, None)?;
                // Keep the original conflicted journal until explicitly discarded. This also
                // avoids losing it if the user later discards or removes the copy.
                return self.open(&journal.current.id).map(Some);
            }
            DraftAction::Discard => {
                self.remove_journal(id, expected)?;
                if snapshot.disk.is_none() {
                    return Ok(None);
                }
            }
        }
        self.open(id).map(Some)
    }

    fn write_journal(&self, id: &str, journal: &mut Journal) -> Result<(), String> {
        journal.token = new_id();
        while journal.undo.len() + journal.redo.len() > HISTORY {
            if !journal.undo.is_empty() {
                journal.undo.remove(0);
            } else {
                journal.redo.remove(0);
            }
        }
        let bytes = loop {
            let bytes = serde_json::to_vec(&journal).map_err(error)?;
            if bytes.len() <= MAX_JOURNAL {
                break bytes;
            }
            if !journal.undo.is_empty() {
                journal.undo.remove(0);
            } else if !journal.redo.is_empty() {
                journal.redo.remove(0);
            } else {
                return Err("Atlas recovery exceeds its size limit.".into());
            }
        };
        let dir = self
            .journals(true)?
            .ok_or("Missing atlas recovery directory.")?;
        let path = dir.path.join(format!("{id}.json"));
        write_atomic(&path, &bytes, absent_or_metadata(&path)?.is_none(), || {
            self.store.verify_root()?;
            dir.verify()
        })
    }

    fn remove_journal(&self, id: &str, token: &str) -> Result<(), String> {
        let dir = self
            .journals(false)?
            .ok_or("Missing atlas recovery directory.")?;
        if self.journal(id)?.is_none_or(|j| j.token != token) {
            return Err("Recovery journal changed before removal.".into());
        }
        dir.verify()?;
        fs::remove_file(dir.path.join(format!("{id}.json"))).map_err(error)
    }

    fn write_map(&self, map: &MapDoc, expected: Option<&str>) -> Result<(), String> {
        map.validate()?;
        let assets = self
            .folder(ASSETS, false)?
            .ok_or("Atlas assets are missing.")?;
        let asset = subdir(&assets.path, &map.asset, false)?
            .ok_or("This map's raster asset is missing.")?;
        let manifest =
            read(&asset.path.join(MANIFEST), 1024)?.ok_or("Raster manifest is missing.")?;
        if parse_raster(&manifest)? != map.raster {
            return Err("The raster asset dimensions changed.".into());
        }
        let bytes = map_bytes(map)?;
        let dir = self
            .folder(MAPS, true)?
            .ok_or("Missing atlas maps directory.")?;
        let path = dir.path.join(format!("{}.json", map.id));
        let verify = || {
            self.store.verify_root()?;
            dir.verify()?;
            asset.verify()?;
            if read(&path, MAX_MAP_BYTES)?
                .as_deref()
                .map(digest)
                .as_deref()
                != expected
            {
                return Err("Conflict: map changed on disk.".into());
            }
            Ok(())
        };
        verify()?;
        write_atomic(&path, &bytes, expected.is_none(), verify)
    }

    pub(crate) fn import(&self, source: &Path, title: String) -> Result<OpenMap, String> {
        let _guard = self.store.begin_write()?;
        if !super::label(&title) {
            return Err("Enter a map name before importing.".into());
        }
        let (id, dimensions) = self.add_asset(source)?;
        let map = MapDoc::new(id.clone(), title, dimensions);
        self.write_map(&map, None)?;
        self.open(&id)
    }
    fn add_asset(&self, source: &Path) -> Result<(String, Raster), String> {
        let source = open_regular(source, raster::MAX_SOURCE_BYTES)?
            .ok_or("The selected PNG is missing.")?;
        let assets = self
            .folder(ASSETS, true)?
            .ok_or("Missing atlas assets directory.")?;
        let temp = tempfile::Builder::new()
            .prefix(".atlas-import-")
            .tempdir_in(&assets.path)
            .map_err(error)?;
        let dimensions = build_asset(source, temp.path())?;
        let id = new_id();
        let asset = assets.path.join(&id);
        self.store.verify_root()?;
        assets.verify()?;
        if absent_or_metadata(&asset)?.is_some() {
            return Err("Raster already exists.".into());
        }
        fs::rename(temp.path(), &asset).map_err(error)?;
        Ok((id, dimensions))
    }
    pub(crate) fn delete(&self, id: &str, expected: &str) -> Result<(), String> {
        let _guard = self.store.begin_write()?;
        if let Some(bytes) = self.raw_map(id)? {
            if super::document::version(&bytes)? == 2 {
                return self.delete_vector(id, expected);
            }
        }
        let snapshot = self.snapshot(id)?;
        check_token(&snapshot, expected)?;
        if snapshot.journal.as_ref().is_some_and(|draft| !draft.clean) {
            return Err("Save or discard the atlas recovery draft first.".into());
        }
        let (_, saved) = snapshot.disk.as_ref().ok_or("Map no longer exists.")?;
        self.chronology().check_map_change(&saved.into(), None)?;
        let dir = self
            .folder(MAPS, false)?
            .ok_or("Atlas maps directory is missing.")?;
        let path = dir.path.join(format!("{id}.json"));
        let metadata = absent_or_metadata(&path)?.ok_or("Map no longer exists.")?;
        if metadata.permissions().readonly() {
            return Err("Map is read-only.".into());
        }
        dir.verify()?;
        let live = read(&path, MAX_MAP_BYTES)?.ok_or("Map no longer exists.")?;
        if snapshot
            .disk
            .as_ref()
            .is_none_or(|disk| digest(&live) != disk.0)
        {
            return Err("Conflict: map changed on disk.".into());
        }
        fs::remove_file(path).map_err(error)
    }

    pub(crate) fn tile(&self, asset: &str, z: u32, x: u32, y: u32) -> Result<Vec<u8>, String> {
        id_ok(asset)?;
        if z > MAX_AXIS.ilog2() || x >= MAX_AXIS / TILE || y >= MAX_AXIS / TILE {
            return Err("Invalid atlas tile coordinate.".into());
        }
        let assets = self
            .folder(ASSETS, false)?
            .ok_or("Atlas assets are missing.")?;
        let asset = subdir(&assets.path, asset, false)?.ok_or("Raster asset is missing.")?;
        let manifest =
            read(&asset.path.join(MANIFEST), 1024)?.ok_or("Raster manifest is missing.")?;
        let (width, height) = parse_raster(&manifest)?
            .tile(z, x, y)
            .ok_or("Tile outside raster.")?;
        let level =
            subdir(&asset.path, &z.to_string(), false)?.ok_or("Raster level is missing.")?;
        let bytes = read(
            &level.path.join(format!("{x}-{y}.png")),
            raster::MAX_TILE_BYTES,
        )?
        .ok_or("Raster tile is missing.")?;
        raster::validate_tile(&bytes, width, height)?;
        level.verify()?;
        Ok(bytes)
    }

    pub(crate) fn links(&self, article: &str, offset: usize) -> Result<Vec<FeatureLink>, String> {
        id_ok(article)?;
        let Some(dir) = self.folder(MAPS, false)? else {
            return Ok(Vec::new());
        };
        let mut paths = fs::read_dir(&dir.path)
            .map_err(error)?
            .collect::<Result<Vec<_>, _>>()
            .map_err(error)?;
        paths.sort_by_key(|e| e.file_name());
        let mut results = Vec::new();
        let mut remaining = offset;
        for entry in paths {
            let Some(id) = parse_map_name(entry.file_name().to_str().unwrap_or_default()) else {
                continue;
            };
            if let Some((_, map)) = self.catalog(&id)? {
                for era in &map.eras {
                    for (feature, item) in &era.features {
                        if item.article.as_deref() != Some(article) {
                            continue;
                        }
                        if remaining > 0 {
                            remaining -= 1;
                            continue;
                        }
                        results.push(FeatureLink {
                            map: map.id.clone(),
                            map_title: map.title.clone(),
                            era: era.id.clone(),
                            era_name: era.name.clone(),
                            feature: feature.clone(),
                            name: item.name.clone(),
                        });
                        if results.len() == 100 {
                            return Ok(results);
                        }
                    }
                }
            }
        }
        Ok(results)
    }

    pub(crate) fn validate_tree(&self, check_tiles: bool) -> Result<(), String> {
        if self.maps()?.iter().any(|map| map.recovery) {
            return Err("Save or discard atlas drafts before synchronizing.".into());
        }
        let Some(root) = self.root(false)? else {
            return Ok(());
        };
        let mut stack = vec![root];
        let mut tree = AtlasTree::default();
        while let Some(dir) = stack.pop() {
            dir.verify()?;
            for item in fs::read_dir(&dir.path).map_err(error)? {
                let path = item.map_err(error)?.path();
                let relative = path
                    .strip_prefix(self.store.root())
                    .map_err(error)?
                    .iter()
                    .map(|p| p.to_str().ok_or("Invalid atlas path encoding."))
                    .collect::<Result<Vec<_>, _>>()?
                    .join("/");
                let meta = absent_or_metadata(&path)?.ok_or("Atlas file disappeared.")?;
                if meta.is_dir() {
                    tree.directory(&relative)?;
                    stack.push(CheckedDir {
                        identity: directory_handle(&path)?,
                        path,
                    });
                } else if meta.is_file() {
                    tree.file(&relative, meta.len(), |limit| {
                        read(&path, limit)?.ok_or_else(|| "Atlas file disappeared.".into())
                    })?;
                } else {
                    return Err("Atlas must use regular files and directories.".into());
                }
            }
        }
        tree.finish(|path, w, h| {
            if check_tiles {
                let path = self.store.root().join(path);
                directory_handle(path.parent().ok_or("Missing raster level.")?)?;
                let bytes = read(&path, raster::MAX_TILE_BYTES)?.ok_or("Missing atlas tile.")?;
                raster::validate_tile(&bytes, w, h)
                    .map_err(|e| format!("Invalid atlas tile {}: {e}", path.display()))?;
            }
            Ok(())
        })
    }
}

fn check_token(snapshot: &Snapshot, expected: &str) -> Result<(), String> {
    if snapshot.token()? != expected {
        return Err("The atlas changed. Reopen the map before continuing.".into());
    }
    Ok(())
}

fn parse_map_name(name: &str) -> Option<String> {
    name.strip_suffix(".json")
        .filter(|id| stable_id(id))
        .map(str::to_owned)
}

pub(crate) fn parse_raster(bytes: &[u8]) -> Result<Raster, String> {
    let size: Raster = serde_json::from_slice(bytes).map_err(error)?;
    size.valid()
        .then_some(size)
        .ok_or_else(|| "Invalid atlas raster dimensions.".into())
}

fn coord(s: &str) -> Option<u32> {
    let value = s.parse::<u32>().ok()?;
    (value.to_string() == s).then_some(value)
}

type TileKey = (u32, u32, u32);

#[derive(Default)]
struct AssetTree {
    raster: Option<Raster>,
    tiles: BTreeMap<TileKey, String>,
}

#[derive(Default)]
pub(crate) struct AtlasTree {
    maps: Vec<(String, Raster)>,
    assets: BTreeMap<String, AssetTree>,
}

impl AtlasTree {
    pub(crate) fn directory(&mut self, path: &str) -> Result<(), String> {
        match path.split('/').collect::<Vec<_>>().as_slice() {
            [ATLAS] | [ATLAS, MAPS | ASSETS] => Ok(()),
            [ATLAS, ASSETS, asset] if stable_id(asset) => {
                self.assets.entry((*asset).into()).or_default();
                Ok(())
            }
            [ATLAS, ASSETS, asset, z]
                if stable_id(asset) && coord(z).is_some_and(|z| z <= MAX_AXIS.ilog2()) =>
            {
                Ok(())
            }
            _ => Err("Unexpected atlas directory. Review the atlas tree in Git or on disk.".into()),
        }
    }

    pub(crate) fn file(
        &mut self,
        path: &str,
        size: u64,
        read_file: impl FnOnce(usize) -> Result<Vec<u8>, String>,
    ) -> Result<(), String> {
        match path.split('/').collect::<Vec<_>>().as_slice() {
            [ATLAS, MAPS, name] => {
                let id = parse_map_name(name).ok_or("Invalid atlas map filename.")?;
                if size > LIMIT as u64 {
                    return Err("Atlas metadata exceeds 4 MiB.".into());
                }
                let map = Document::parse(&read_file(LIMIT)?, &id)?;
                self.maps.extend(map.assets());
            }
            [ATLAS, ASSETS, id, MANIFEST] if stable_id(id) && size <= 1024 => {
                self.assets.entry((*id).into()).or_default().raster =
                    Some(parse_raster(&read_file(1024)?)?);
            }
            [ATLAS, ASSETS, id, z, tile]
                if stable_id(id) && (33..=raster::MAX_TILE_BYTES as u64).contains(&size) =>
            {
                let z = coord(z).ok_or("Invalid atlas tile level.")?;
                let (x, y) = tile
                    .strip_suffix(".png")
                    .and_then(|s| s.split_once('-'))
                    .ok_or("Invalid atlas tile filename.")?;
                let key = (
                    z,
                    coord(x).ok_or("Invalid atlas tile x coordinate.")?,
                    coord(y).ok_or("Invalid atlas tile y coordinate.")?,
                );
                self.assets
                    .entry((*id).into())
                    .or_default()
                    .tiles
                    .insert(key, path.into());
            }
            _ => {
                return Err(
                    "Unexpected atlas file or size. Review the atlas tree in Git or on disk."
                        .into(),
                )
            }
        }
        Ok(())
    }

    pub(crate) fn finish(
        self,
        mut validate_tile: impl FnMut(&str, u32, u32) -> Result<(), String>,
    ) -> Result<(), String> {
        for (id, expected) in self.maps {
            if self.assets.get(&id).and_then(|asset| asset.raster) != Some(expected) {
                return Err("A map references a missing or incompatible raster asset.".into());
            }
        }
        for asset in self.assets.into_values() {
            let image = asset.raster.ok_or("Atlas raster manifest is missing.")?;
            if asset.tiles.len() != image.tile_count() {
                return Err("The atlas raster pyramid has missing or extra tiles.".into());
            }
            for ((z, x, y), path) in asset.tiles {
                let (w, h) = image
                    .tile(z, x, y)
                    .ok_or("Atlas tile is outside its raster pyramid.")?;
                validate_tile(&path, w, h)?;
            }
        }
        Ok(())
    }
}
