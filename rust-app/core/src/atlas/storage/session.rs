//! Applied changes are published by swapping a small recovery head, never by editing the map.
use super::*;
use crate::atlas::vector::{Change, MapV2, Request, View};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(super) struct Head {
    version: u32,
    map: String,
    base: String,
    checkpoint: String,
    pub(super) saved: String,
    pub(super) current: String,
    patches: Vec<String>,
    cursor: usize,
    nonce: String,
}
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Segment {
    before: String,
    after: String,
    forward: Change,
    reverse: Change,
}
fn hash(text: &str) -> String {
    digest(text.as_bytes())
}
fn hex(key: &str) -> bool {
    key.len() == 64 && key.bytes().all(|b| b.is_ascii_hexdigit())
}
fn blob(dir: &CheckedDir, key: &str) -> Result<Vec<u8>, String> {
    if !hex(key) {
        return Err("Invalid recovery key".into());
    }
    let raw = read(&dir.path.join(key), LIMIT * 3)?.ok_or("Missing recovery record")?;
    if digest(&raw) != key {
        return Err("Corrupt recovery record. Preserve the journal for repair.".into());
    }
    Ok(raw)
}
fn keep(dir: &CheckedDir, raw: &[u8]) -> Result<String, String> {
    let key = digest(raw);
    let path = dir.path.join(&key);
    if absent_or_metadata(&path)?.is_some() {
        blob(dir, &key)?;
    } else {
        write_atomic(&path, raw, true, || dir.verify())?
    }
    Ok(key)
}
fn head(dir: &CheckedDir, id: &str) -> Result<Option<(String, Head)>, String> {
    let Some(bytes) = read(&dir.path.join("head.json"), 16384)? else {
        return Ok(None);
    };
    let h: Head = serde_json::from_slice(&bytes).map_err(error)?;
    if h.version != 1
        || h.map != id
        || !hex(&h.base)
        || !hex(&h.saved)
        || !hex(&h.current)
        || !hex(&h.checkpoint)
        || h.cursor > h.patches.len()
        || h.patches.len() > 64
        || !h.patches.iter().all(|k| hex(k))
    {
        return Err("Invalid recovery head".into());
    }
    Ok(Some((digest(&bytes), h)))
}
fn segment(dir: &CheckedDir, key: &str) -> Result<Segment, String> {
    serde_json::from_slice(&blob(dir, key)?).map_err(error)
}
fn step(raw: &mut String, p: &Segment, forward: bool) -> Result<(), String> {
    let (before, after, change) = if forward {
        (&p.before, &p.after, &p.forward)
    } else {
        (&p.after, &p.before, &p.reverse)
    };
    if &hash(raw) != before {
        return Err("Recovery chain diverged".into());
    }
    change.apply(raw)?;
    if &hash(raw) != after {
        return Err("Recovery checksum mismatch".into());
    }
    Ok(())
}
// Each blob is content-addressed. Verify links and inverse payloads while replaying,
// then hash the reconstructed bytes once. No intermediate state is exposed.
fn replay(
    dir: &CheckedDir,
    raw: &mut String,
    start: &str,
    keys: &[String],
    end: Option<&str>,
) -> Result<(), String> {
    let mut current = start.to_owned();
    for key in keys {
        let p = segment(dir, key)?;
        let a = &p.forward;
        let b = &p.reverse;
        if p.before != current
            || !hex(&p.after)
            || a.start != b.start
            || a.text.len() != b.removed
            || raw.get(a.start..a.start.checked_add(a.removed).ok_or("Patch overflow")?)
                != Some(&b.text)
        {
            return Err("Invalid recovery chain or inverse".into());
        }
        a.apply(raw)?;
        current = p.after;
    }
    if end.is_some_and(|e| e != current) || hash(raw) != current {
        return Err("Recovery checksum mismatch".into());
    }
    Ok(())
}
mod vertex;
pub(crate) use vertex::VertexSession;
pub(crate) struct Session {
    pub(super) doc: MapV2,
    raw: String,
    pub(super) state: Head,
    revision: Option<String>,
    conflict: bool,
}
impl Session {
    fn token(&self) -> String {
        hash(&format!(
            "{}:{}",
            self.state.base,
            self.revision.as_deref().unwrap_or_default()
        ))
    }
    fn view(&self, old: &str, created: Vec<String>, notice: String) -> View {
        self.reply(Change::between(old, &self.raw), created, notice)
    }
    fn reply(&self, change: Change, created: Vec<String>, notice: String) -> View {
        View {
            vertex: None,
            map: self.doc.id.clone(),
            token: self.token(),
            dirty: self.state.current != self.state.saved,
            conflict: self.conflict,
            undo: self.state.cursor > 0,
            redo: self.state.cursor < self.state.patches.len(),
            change,
            created,
            notice,
        }
    }
    fn verify(&self, dir: &CheckedDir) -> Result<(), String> {
        dir.verify()?;
        if head(dir, &self.doc.id)?.map(|p| p.0) != self.revision {
            return Err("Recovery changed. Reopen the map.".into());
        }
        Ok(())
    }
    fn publish(&mut self, dir: &CheckedDir) -> Result<(), String> {
        self.state.nonce = new_id();
        let raw = serde_json::to_vec(&self.state).map_err(error)?;
        write_atomic(
            &dir.path.join("head.json"),
            &raw,
            self.revision.is_none(),
            || self.verify(dir),
        )?;
        self.revision = Some(digest(&raw));
        Ok(())
    }
    fn append(&mut self, dir: &CheckedDir, doc: MapV2, new: String) -> Result<Change, String> {
        if new == self.raw {
            return Ok(Change::between(&self.raw, &self.raw));
        }
        let forward = Change::between(&self.raw, &new);
        let reverse = Change {
            start: forward.start,
            removed: forward.text.len(),
            text: self.raw[forward.start..forward.start + forward.removed].into(),
        };
        let patch = Segment {
            before: self.state.current.clone(),
            after: hash(&new),
            forward,
            reverse,
        };
        self.checkpoint(dir)?;
        self.doc = doc;
        self.raw = new;
        self.record(dir, patch)
    }
    fn checkpoint(&mut self, dir: &CheckedDir) -> Result<(), String> {
        if self.state.cursor == 0 && self.state.patches.is_empty() {
            self.state.checkpoint = keep(dir, self.raw.as_bytes())?;
        }
        Ok(())
    }
    fn record(&mut self, dir: &CheckedDir, patch: Segment) -> Result<Change, String> {
        let encoded = serde_json::to_vec(&patch).map_err(error)?;
        if encoded.len() > LIMIT * 2 {
            return Err("Too large to retain an inverse transaction".into());
        }

        let mut expired = self.state.patches.split_off(self.state.cursor);
        self.state.patches.push(keep(dir, &encoded)?);
        self.state.cursor += 1;
        let mut size = 0;
        let mut keep_count = 0;
        for k in self.state.patches.iter().rev() {
            size += fs::metadata(dir.path.join(k)).map_err(error)?.len();
            if keep_count > 0 && (size > 32 * 1024 * 1024 || keep_count >= 64) {
                break;
            }
            keep_count += 1;
        }
        // Leave space for another batch instead of rewriting the checkpoint on
        // every subsequent gesture. Always retain the most recent inverse.
        if self.state.cursor > 64 {
            keep_count = keep_count.min(48)
        }
        let trim = self.state.cursor - keep_count;
        if trim > 0 {
            let mut checkpoint =
                String::from_utf8(blob(dir, &self.state.checkpoint)?).map_err(error)?;
            replay(
                dir,
                &mut checkpoint,
                &self.state.checkpoint,
                &self.state.patches[..trim],
                None,
            )?;
            expired.extend(self.state.patches.drain(..trim));
            expired.push(self.state.checkpoint.clone());
            self.state.checkpoint = keep(dir, checkpoint.as_bytes())?;
            self.state.cursor -= trim;
        }
        self.state.current = patch.after;

        self.publish(dir)?;
        for k in expired {
            if !self.state.patches.contains(&k)
                && k != self.state.checkpoint
                && dir.verify().is_ok()
            {
                let _ = fs::remove_file(dir.path.join(k));
            }
        }
        Ok(patch.forward)
    }
}
impl Atlas<'_> {
    fn recovery_root(&self, create: bool) -> Result<Option<CheckedDir>, String> {
        self.store.verify_root()?;
        let Some(dir) = subdir(self.data, "atlas-recovery-v2", create)? else {
            return Ok(None);
        };
        subdir(
            &dir.path,
            &digest(self.store.root().as_os_str().as_encoded_bytes()),
            create,
        )
    }
    fn vector_dir(&self, id: &str, create: bool) -> Result<Option<CheckedDir>, String> {
        id_ok(id)?;
        let Some(root) = self.recovery_root(create)? else {
            return Ok(None);
        };
        subdir(&root.path, id, create)
    }
    pub(super) fn recoveries(&self) -> Result<BTreeSet<String>, String> {
        let mut ids = BTreeSet::new();
        if let Some(root) = self.recovery_root(false)? {
            for d in fs::read_dir(root.path).map_err(error)? {
                let id = d
                    .map_err(error)?
                    .file_name()
                    .into_string()
                    .map_err(|_| "Invalid recovery directory")?;
                if let Some(dir) = self.vector_dir(&id, false)? {
                    if let Some((_, h)) = head(&dir, &id)? {
                        if h.current != h.saved
                            && self.raw_map(&id)?.as_deref().map(digest).as_ref()
                                != Some(&h.current)
                        {
                            ids.insert(id);
                        }
                    }
                }
            }
        }
        Ok(ids)
    }
    pub(super) fn resume(&self, id: &str) -> Result<Session, String> {
        let dir = self.vector_dir(id, false)?;
        let disk = self.raw_map(id);
        let digest_disk = disk
            .as_ref()
            .ok()
            .and_then(|b| b.as_ref())
            .map(|r| digest(r));
        if let Some(dir) = dir {
            if let Some((token, mut state)) = head(&dir, id)? {
                let changed = digest_disk.as_ref() != Some(&state.base);
                if !changed || state.current != state.saved {
                    drop(disk);
                    let mut raw =
                        String::from_utf8(blob(&dir, &state.checkpoint)?).map_err(error)?;
                    replay(
                        &dir,
                        &mut raw,
                        &state.checkpoint,
                        &state.patches[..state.cursor],
                        Some(&state.current),
                    )?;
                    let doc = MapV2::parse(raw.as_bytes())?;
                    if doc.id != id || doc.encode_validated()? != raw.as_bytes() {
                        return Err("Wrong recovery map".into());
                    }
                    let completed = digest_disk.as_ref() == Some(&state.current);
                    if completed {
                        state.base = state.current.clone();
                        state.saved = state.current.clone();
                    }
                    return Ok(Session {
                        doc,
                        raw,
                        state,
                        revision: Some(token),
                        conflict: changed && !completed,
                    });
                }
            }
        }
        let bytes = disk?.ok_or("Map no longer exists")?;
        let doc = MapV2::parse(&bytes)?;
        if doc.id != id {
            return Err("Wrong map ID".into());
        }
        let raw = String::from_utf8(doc.encode_validated()?).map_err(error)?;
        let key = hash(&raw);
        let revision = match self.vector_dir(id, false)? {
            Some(dir) => head(&dir, id)?.map(|x| x.0),
            None => None,
        };
        let state = Head {
            version: 1,
            map: id.into(),
            base: digest_disk.ok_or("Missing disk digest")?,
            checkpoint: key.clone(),
            current: key.clone(),
            saved: key,
            patches: vec![],
            cursor: 0,
            nonce: new_id(),
        };
        Ok(Session {
            doc,
            state,
            raw,
            revision,
            conflict: false,
        })
    }
    // Called under the same workspace write guard as v1 deletion. Only the
    // saved metadata is removed; raster assets and recovery records are retained.
    pub(super) fn delete_vector(&self, id: &str, expected: &str) -> Result<(), String> {
        let mut session = self.resume(id)?;
        if session.token() != expected {
            return Err("Map revision changed. Reopen the map.".into());
        }
        if session.conflict || session.state.current != session.state.saved {
            return Err("Save or discard the vector recovery draft first.".into());
        }
        if self.journal(id)?.is_some_and(|j| !j.clean) {
            return Err("Resolve the legacy atlas recovery draft first.".into());
        }
        self.chronology()
            .check_map_change(&Catalog::from(&session.doc), None)?;
        let recovery = self.vector_dir(id, false)?;
        if let Some(dir) = &recovery {
            session.verify(dir)?;
            for entry in fs::read_dir(&dir.path).map_err(error)? {
                let filename = entry.map_err(error)?.file_name();
                let name = filename.to_string_lossy();
                if name.starts_with("sketch-") && name.ends_with(".json") {
                    return Err("Finish or discard saved sketches in all map eras first.".into());
                }
            }
        }
        let dir = self
            .folder(MAPS, false)?
            .ok_or("Atlas maps directory is missing.")?;
        let path = dir.path.join(format!("{id}.json"));
        let metadata = absent_or_metadata(&path)?.ok_or("Map no longer exists.")?;
        if metadata.permissions().readonly() {
            return Err("Map is read-only.".into());
        }
        self.store.verify_root()?;
        dir.verify()?;
        let live = read(&path, LIMIT)?.ok_or("Map no longer exists.")?;
        if digest(&live) != session.state.base {
            return Err("Conflict: map changed on disk.".into());
        }
        if let Some(recovery) = &recovery {
            // A save interrupted after replacing the map but before publishing
            // its clean head is already reconciled by resume(). Persist that
            // reconciliation before unlinking, so recovery cannot resurrect it.
            if head(recovery, id)?.is_some_and(|(_, h)| h.current != h.saved) {
                session.publish(recovery)?;
            }
            session.verify(recovery)?;
        }
        self.store.verify_root()?;
        dir.verify()?;
        if read(&path, LIMIT)?.as_deref().map(digest).as_ref() != Some(&session.state.base) {
            return Err("Conflict: map changed on disk.".into());
        }
        fs::remove_file(path).map_err(error)
    }
    fn check_vector(&self, old: Option<&Catalog>, doc: &MapV2) -> Result<(), String> {
        let next = Catalog::from(doc);
        if let Some(saved) = old {
            self.chronology().check_map_change(saved, Some(&next))?
        }
        self.store.check_article_links(next.article_links(old))?;
        for (id, size) in doc.assets() {
            let assets = self.folder(ASSETS, false)?.ok_or("Missing assets")?;
            let dir = subdir(&assets.path, &id, false)?.ok_or("Missing asset")?;
            let manifest =
                read(&dir.path.join(MANIFEST), 1024)?.ok_or("Missing raster manifest")?;
            if parse_raster(&manifest)? != size {
                return Err("Raster changed".into());
            }
            dir.verify()?;
        }
        Ok(())
    }
    fn write_vector(&self, doc: &MapV2, expected: Option<&str>) -> Result<(), String> {
        let raw = doc.bytes()?;
        self.write_checked(doc, &raw, expected)
    }
    fn write_checked(&self, doc: &MapV2, raw: &[u8], expected: Option<&str>) -> Result<(), String> {
        let dir = self.folder(MAPS, true)?.ok_or("Missing map directory")?;
        let prev = self.catalog(&doc.id)?;
        self.check_vector(prev.as_ref().map(|p| &p.1), doc)?;
        write_atomic(
            &dir.path.join(format!("{}.json", doc.id)),
            raw,
            expected.is_none(),
            || {
                self.store.verify_root()?;
                dir.verify()?;
                if self.raw_map(&doc.id)?.as_deref().map(digest).as_deref() != expected {
                    return Err("Atlas changed on disk".into());
                }
                Ok(())
            },
        )
    }
    pub(crate) fn vector(&self, request: Request) -> Result<View, String> {
        if let Request::Open { map } = request {
            return Ok(self.resume(&map)?.view("", vec![], String::new()));
        }
        let _writer = self.store.begin_write()?;
        match request {
            Request::Open { .. } => unreachable!(),
            Request::Plan { .. } | Request::Apply { .. } => Err("Use workspace planning".into()),
            Request::Practice => {
                let mut doc = MapV2::parse(include_bytes!(
                    "../../../../docs/vector-editor/example-map.json"
                ))?;
                doc.id = new_id();
                self.write_vector(&doc, None)?;
                Ok(self.resume(&doc.id)?.view(
                    "",
                    vec![],
                    "Practice map created. Select West and drag a border node with Nodes.".into(),
                ))
            }
            Request::New { title, extent } => {
                let id = new_id();
                self.write_vector(&MapV2::blank(id.clone(), title, extent), None)?;
                Ok(self
                    .resume(&id)?
                    .view("", vec![], "Created vector map".into()))
            }
            Request::Upgrade { map, expected } => {
                let old = self.open(&map)?;
                if old.dirty || old.token != expected {
                    return Err("Save v1 edits and reopen first".into());
                }
                let bytes = self.raw_map(&map)?.ok_or("Missing map")?;
                if parse_map(&bytes, &map)? != old.map {
                    return Err("V1 changed before conversion".into());
                }
                let doc = MapV2::migrate(&old.map)?;
                let dir = self.vector_dir(&map, true)?.unwrap();
                let backup = keep(&dir, &bytes)?;
                if let Some(j) = self.journals(false)? {
                    if let Some(raw) = read(&j.path.join(format!("{map}.json")), MAX_JOURNAL)? {
                        keep(&dir, &raw)?;
                    }
                }
                let receipt = dir.path.join(format!("upgrade-{backup}.json"));
                let report =
                    serde_json::to_vec(&(&backup, digest(&doc.bytes()?))).map_err(error)?;
                write_atomic(
                    &receipt,
                    &report,
                    absent_or_metadata(&receipt)?.is_none(),
                    || dir.verify(),
                )?;
                self.write_vector(&doc, Some(&backup))?;
                Ok(self.resume(&map)?.view(
                    "",
                    vec![],
                    format!(
                        "Upgraded. Original backup: {}",
                        dir.path.join(backup).display()
                    ),
                ))
            }
            Request::Edit {
                map,
                expected,
                era,
                command,
            } => self.modify(&map, &expected, |doc| doc.apply(&era, *command)),
            Request::History {
                map,
                expected,
                action_kind,
            } => {
                let mut s = self.resume(&map)?;
                if s.token() != expected {
                    return Err("Map revision changed".into());
                }
                let dir = self.vector_dir(&map, true)?.unwrap();
                s.verify(&dir)?;
                let prior = s.raw.clone();
                let mut notice = String::new();
                match action_kind.as_str() {
                    "copy" => {
                        let mut copy = s.doc.clone();
                        copy.id = new_id();
                        self.write_vector(&copy, None)?;
                        return Ok(self.resume(&copy.id)?.view(
                            "",
                            vec![],
                            "Saved independent copy. Original recovery retained.".into(),
                        ));
                    }
                    "discard" => {
                        if s.revision.is_some() {
                            s.verify(&dir)?;
                            fs::remove_file(dir.path.join("head.json")).map_err(error)?;
                        }
                        return Ok(self.resume(&map)?.view(
                            &prior,
                            vec![],
                            "Discarded recovery".into(),
                        ));
                    }
                    _ if s.conflict => {
                        return Err("Saved map changed. Save a copy before discarding.".into())
                    }
                    "save" => {
                        if s.state.saved != s.state.current {
                            self.write_vector(&s.doc, Some(&s.state.base))?;
                            s.state.saved = s.state.current.clone();
                            s.state.base = s.state.current.clone();
                            notice = "Atlas saved".into();
                            if let Err(e) = s.publish(&dir) {
                                notice = format!("Atlas saved. Checkpoint pending: {e}")
                            }
                        }
                    }
                    "undo" | "redo" => {
                        let fwd = action_kind == "redo";
                        let idx = if fwd {
                            s.state.cursor
                        } else {
                            s.state.cursor.checked_sub(1).ok_or("No undo")?
                        };
                        let key = s.state.patches.get(idx).ok_or("No redo")?;
                        step(&mut s.raw, &segment(&dir, key)?, fwd)?;
                        let doc = MapV2::parse(s.raw.as_bytes())?;
                        if doc.id != map {
                            return Err("Invalid history map".into());
                        }
                        self.check_vector(Some(&Catalog::from(&s.doc)), &doc)?;
                        s.doc = doc;
                        s.state.current = hash(&s.raw);
                        s.state.cursor = idx + usize::from(fwd);
                        s.publish(&dir)?;
                    }
                    _ => return Err("Unknown history action".into()),
                }
                Ok(s.view(&prior, vec![], notice))
            }
        }
    }
    pub(crate) fn modify(
        &self,
        id: &str,
        expected: &str,
        change: impl FnOnce(&MapV2) -> Result<(MapV2, Vec<String>), String>,
    ) -> Result<View, String> {
        let mut s = self.resume(id)?;
        if s.conflict || s.token() != expected {
            return Err("Reopen the changed map before editing".into());
        }
        let dir = self.vector_dir(id, true)?.unwrap();
        s.verify(&dir)?;
        let (doc, created) = change(&s.doc)?;
        let raw = String::from_utf8(doc.bytes()?).map_err(error)?;
        self.check_vector(Some(&Catalog::from(&s.doc)), &doc)?;
        let change = s.append(&dir, doc, raw)?;
        Ok(s.reply(change, created, String::new()))
    }
}
use crate::atlas::vector::{exchange, Art, Child, Container, Item};
pub(crate) struct Plan {
    pub preview: View,
    expected: String,
    next: MapV2,
}
impl Atlas<'_> {
    pub(crate) fn plan(
        &self,
        map: &str,
        expected: &str,
        edit: impl FnOnce(&MapV2) -> Result<(MapV2, Vec<String>), String>,
    ) -> Result<Plan, String> {
        let s = self.resume(map)?;
        if s.token() != expected || s.conflict {
            return Err("Reopen the changed map first".into());
        }
        let (next, created) = edit(&s.doc)?;
        let raw = String::from_utf8(next.bytes()?).map_err(error)?;
        self.check_vector(Some(&Catalog::from(&s.doc)), &next)?;
        let mut preview = s.view(&s.raw, created, String::new());
        preview.notice = format!(
            "Preview • {} created • {} bytes after edit. Check adjacent features before applying.",
            preview.created.len(),
            raw.len()
        );
        preview.change = Change::between(&s.raw, &raw);
        preview.token = new_id();
        Ok(Plan {
            preview,
            next,
            expected: expected.into(),
        })
    }
    pub(crate) fn accept(&self, p: Plan, receipt: &str) -> Result<View, String> {
        if receipt != p.preview.token {
            return Err("Wrong preview receipt".into());
        }
        let _lock = self.store.begin_write()?;
        self.modify(&p.preview.map, &p.expected, |_| {
            Ok((p.next, p.preview.created))
        })
    }
    pub(crate) fn import_vector(
        &self,
        map: &str,
        expected: &str,
        era: &str,
        kind: &str,
        path: &Path,
    ) -> Result<Plan, String> {
        let _lock = self.store.begin_write()?;
        let mut plan = self.plan(map, expected, |doc| {
            if kind == "svg" {
                let bytes = read(path, 16 * 1024 * 1024)?.ok_or("Missing SVG")?;
                let res = exchange::review(doc, era, std::str::from_utf8(&bytes).map_err(error)?)?;
                if read(path, 16 * 1024 * 1024)?.as_ref() != Some(&bytes) {
                    return Err("SVG changed while reading".into());
                }
                return Ok(res);
            }
            if kind != "png" {
                return Err("Unsupported vector import".into());
            }
            let mut d = doc.clone();
            let e = d
                .eras
                .iter_mut()
                .find(|e| e.id == era)
                .ok_or("Unknown era")?;
            let (asset, size) = self.add_asset(path)?;
            let k = (d.extent.width as f64 / size.width as f64)
                .min(d.extent.height as f64 / size.height as f64);
            let matrix = [
                k,
                0.,
                0.,
                k,
                (d.extent.width as f64 - size.width as f64 * k) / 2.,
                (d.extent.height as f64 - size.height as f64 * k) / 2.,
            ];
            let id = new_id();
            let layer = new_id();
            let mut c = Container::new("Tracing reference".into());
            e.items.insert(
                id.clone(),
                Item::art(
                    "Reference".into(),
                    Art::Raster {
                        asset,
                        size,
                        matrix,
                    },
                    None,
                ),
            );
            c.children.push(Child::new("item", &id));
            e.layers.insert(layer.clone(), c);
            e.roots.insert(0, layer);
            Ok((d, vec![id]))
        })?;
        if kind == "svg" {
            plan.preview.notice.push_str(" SVG imports as artwork. Groups are flattened, circles and ellipses become approximate cubic curves, and container titles, descriptions and comments are omitted.");
        }
        Ok(plan)
    }
    pub(crate) fn export_vector(
        &self,
        map: &str,
        expected: &str,
        era: &str,
        path: &Path,
    ) -> Result<View, String> {
        let s = self.resume(map)?;
        if s.token() != expected || s.conflict {
            return Err("Reopen the changed map first".into());
        }
        let dir = fs::canonicalize(path.parent().ok_or("Missing folder")?).map_err(error)?;
        if dir.starts_with(self.store.root())
            || dir.starts_with(self.data)
            || path.extension().is_none_or(|s| s != "svg")
        {
            return Err("Use a new .svg file outside Loreforge and this workspace".into());
        }
        let dest = dir.join(path.file_name().ok_or("Invalid name")?);
        let handle = directory_handle(&dir)?;
        let xml = exchange::export(&s.doc, era)?;
        write_atomic(&dest, xml.as_bytes(), true, || {
            if handle != directory_handle(&dir)? || self.resume(map)?.token() != expected {
                return Err("Destination or source changed".into());
            }
            Ok(())
        })?;
        Ok(s.view(
            &s.raw,
            vec![],
            "Exported visible artwork at 1×. Automatic labels, layers, Atlas links and history remain in map JSON.".into(),
        ))
    }
}
use crate::atlas::vector::{SketchAction, SketchData, SketchState};
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Envelope {
    map: String,
    era: String,
    payload: SketchData,
    checksum: String,
}
impl Atlas<'_> {
    pub(crate) fn sketch(
        &self,
        map: &str,
        era: &str,
        action: SketchAction,
    ) -> Result<SketchState, String> {
        const MAX: usize = 8 * 1024 * 1024;
        let _guard = self.store.begin_write()?;
        if !crate::atlas::local_id(era) {
            return Err("Invalid sketch era".into());
        }
        let none = SketchState {
            digest: None,
            data: None,
        };
        let Some(dir) = self.vector_dir(map, matches!(action, SketchAction::Replace { .. }))?
        else {
            return Ok(none);
        };
        let file = dir.path.join(format!("sketch-{era}.json"));
        let raw = read(&file, MAX)?;
        let revision = raw.as_deref().map(digest);
        let verify = || {
            dir.verify()?;
            if read(&file, MAX)?.as_deref().map(digest) != revision {
                return Err("Sketch changed during update".into());
            }
            Ok(())
        };
        let checksum = |s: &SketchData| {
            serde_json::to_vec(&(map, era, s))
                .map(|b| digest(&b))
                .map_err(error)
        };
        match action {
            SketchAction::Read => {
                let Some(raw) = raw else { return Ok(none) };
                let saved: Envelope = serde_json::from_slice(&raw).map_err(error)?;
                if saved.map != map
                    || saved.era != era
                    || checksum(&saved.payload)? != saved.checksum
                {
                    return Err("Invalid sketch checksum".into());
                }
                Ok(SketchState {
                    data: Some(saved.payload),
                    digest: revision,
                })
            }
            SketchAction::Clear { previous } if Some(&previous) == revision.as_ref() => {
                verify()?;
                fs::remove_file(file).map_err(error)?;
                Ok(none)
            }
            SketchAction::Replace { previous, data } if previous == revision => {
                if !hex(&data.origin)
                    || data.knots.len() > 50000
                    || data.name.len() > 200
                    || !crate::atlas::local_id(&data.layer)
                    || !matches!(
                        data.tool.as_str(),
                        "Pencil" | "Pen" | "Bézier" | "Polygon" | "Cut"
                    )
                {
                    return Err("Sketch limit or invalid tool".into());
                }
                let enc = Envelope {
                    map: map.into(),
                    era: era.into(),
                    checksum: checksum(&data)?,
                    payload: data,
                };
                let bytes = serde_json::to_vec(&enc).map_err(error)?;
                if bytes.len() > MAX {
                    return Err("Sketch exceeds 8 MiB".into());
                }
                write_atomic(&file, &bytes, revision.is_none(), verify)?;
                Ok(SketchState {
                    digest: Some(digest(&bytes)),
                    data: None,
                })
            }
            _ => Err("Sketch revision changed. Reopen before replacing.".into()),
        }
    }
}
