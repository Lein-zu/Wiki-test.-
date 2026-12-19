//! One generation-scoped, disposable editor cache. Never trust client geometry or
//! offsets. A receipt binds a checked move to the original private session.
use super::*;
use crate::atlas::vector::VertexDelta;
use crate::atlas::Point;

pub(crate) struct VertexSession {
    s: Session,
    // For sustained editing on medium-sized maps, compare bytes directly.
    // Never trust file timestamps, and never retain multiple disk revisions.
    base: Option<String>,
    pending: Option<(String, VertexDelta, Change)>,
    known: BTreeMap<String, VertexDelta>,
}
fn point(p: Point) -> Result<String, String> {
    Ok(format!(
        "[{}, {}]",
        serde_json::to_string(&p[0]).map_err(error)?,
        serde_json::to_string(&p[1]).map_err(error)?
    ))
}
impl VertexSession {
    pub(crate) fn open(a: &Atlas<'_>, map: &str) -> Result<Self, String> {
        let s = a.resume(map)?;
        Ok(Self {
            s,
            base: None,
            pending: None,
            known: BTreeMap::new(),
        })
    }
    pub(crate) fn initial(&self) -> View {
        self.s.view("", vec![], String::new())
    }
    pub(crate) fn matches(&self, map: &str, expected: &str) -> bool {
        self.s.doc.id == map && self.s.token() == expected && !self.s.conflict
    }
    pub(crate) fn pending(&self) -> bool {
        self.pending.is_some()
    }
    pub(crate) fn plan(&mut self, era: &str, id: &str, p: Point) -> Result<View, String> {
        let s = &mut self.s;
        if s.conflict {
            return Err("Map changed".into());
        }
        let d = s.doc.preview_vertex(era, id, p)?;
        // Only canonical documents enter this path. Newlines in labels are
        // JSON-escaped and IDs are restricted. Match a complete key at the
        // exact depth of the era's table and verify its old value.
        let n = s
            .doc
            .eras
            .iter()
            .position(|e| e.id == era)
            .ok_or("Missing era")?;
        let (offset, prefix) = s
            .raw
            .match_indices("\n      \"vertices\": {")
            .nth(n)
            .ok_or("Unknown vertex layout")?;
        let from = offset + prefix.len();
        let key = format!("\n        \"{id}\": ");
        // The validated ID is known to exist in this era. It must be found
        // before any following table in the canonical encoding.
        let table = &s.raw[from..];
        let start = from + table.find(&key).ok_or("Missing vertex row")? + key.len();
        let old = point(d.before)?;
        let text = point(d.after)?;
        if !s.raw[start..].starts_with(&old) || s.raw.len() - old.len() + text.len() > LIMIT {
            return Err("Invalid vertex splice or map too large".into());
        }
        let change = Change {
            start,
            removed: old.len(),
            text,
        };
        let mut view = s.reply(
            change.clone(),
            vec![],
            format!(
                "Preview • {} affected features. Check shared boundaries before applying.",
                d.owners.len()
            ),
        );
        view.token = new_id();
        view.vertex = Some(d.clone());
        self.pending = Some((view.token.clone(), d, change));
        Ok(view)
    }
    fn checked_dir(&self, a: &Atlas<'_>) -> Result<CheckedDir, String> {
        let s = &self.s;
        let dir = a.vector_dir(&s.doc.id, true)?.ok_or("Missing journal")?;
        s.verify(&dir)?;
        let maps = a.folder(MAPS, false)?.ok_or("Missing maps")?;
        let file = open_regular(&maps.path.join(format!("{}.json", s.doc.id)), LIMIT as u64)?
            .ok_or("Missing map")?;
        let mut f = file.take(LIMIT as u64 + 1);
        let base = self.base.as_deref().map(str::as_bytes);
        let mut offset = 0;
        let mut hasher = Sha256::new();
        let mut buf = vec![0; 128 * 1024];
        loop {
            let n = f.read(&mut buf).map_err(error)?;
            if n == 0 {
                break;
            }
            if let Some(bytes) = base {
                if bytes.get(offset..offset + n) != Some(&buf[..n]) {
                    return Err("Map changed on disk. Reopen before editing.".into());
                }
                offset += n;
            } else {
                hasher.update(&buf[..n]);
            }
        }
        maps.verify()?;
        if base.map_or_else(
            || hex_digest(&hasher.finalize()) != s.state.base,
            |bytes| offset != bytes.len(),
        ) {
            return Err("Map changed on disk. Reopen before editing.".into());
        }
        Ok(dir)
    }
    pub(crate) fn commit(&mut self, a: &Atlas<'_>, receipt: &str) -> Result<View, String> {
        let (token, d, change) = self.pending.take().ok_or("Preview expired")?;
        if token != receipt {
            return Err("Wrong preview receipt".into());
        }
        let _guard = a.store.begin_write()?;
        if self.base.is_none()
            && self.s.state.current == self.s.state.base
            && (1024 * 1024..=40 * 1024 * 1024).contains(&self.s.raw.len())
        {
            self.base = Some(self.s.raw.clone())
        }
        // Check disjoint immutable inputs concurrently for large maps. Both checks
        // finish before the checkpoint or head can be written.
        let raw = self.s.raw.as_bytes();
        let candidate = || {
            let mut h = Sha256::new();
            h.update(&raw[..change.start]);
            h.update(change.text.as_bytes());
            h.update(&raw[change.start + change.removed..]);
            hex_digest(&h.finalize())
        };
        let (dir, after) = if raw.len() > 1_048_576 {
            std::thread::scope(|scope| -> Result<_, String> {
                let worker = std::thread::Builder::new()
                    .spawn_scoped(scope, candidate)
                    .map_err(error)?;
                let dir = self.checked_dir(a)?;
                Ok((dir, worker.join().map_err(|_| "Digest worker failed")?))
            })?
        } else {
            (self.checked_dir(a)?, candidate())
        };
        let s = &mut self.s;
        s.checkpoint(&dir)?;
        let reverse = Change {
            start: change.start,
            removed: change.text.len(),
            text: point(d.before)?,
        };
        change.apply(&mut s.raw)?;
        let patch = Segment {
            before: s.state.current.clone(),
            after,
            forward: change,
            reverse,
        };
        let change = s.record(&dir, patch)?;
        self.known.retain(|key, _| s.state.patches.contains(key));
        if d.owners.len() <= 4096 {
            self.known
                .insert(s.state.patches[s.state.cursor - 1].clone(), d.clone());
        }
        self.install(d, change)
    }
    fn install(&mut self, d: VertexDelta, c: Change) -> Result<View, String> {
        let s = &mut self.s;
        *s.doc
            .eras
            .iter_mut()
            .find(|e| e.id == d.era)
            .and_then(|e| e.vertices.get_mut(&d.id))
            .ok_or("Missing validated vertex")? = d.after;
        let mut v = s.reply(c, vec![], String::new());
        v.vertex = Some(d);
        Ok(v)
    }
    pub(crate) fn save(&mut self, a: &Atlas<'_>) -> Result<View, String> {
        self.pending = None;
        self.base = None;
        let _guard = a.store.begin_write()?;
        let dir = self.checked_dir(a)?;
        let s = &mut self.s;
        let mut notice = String::new();
        if s.state.current != s.state.saved {
            // A publication must pass the full validator, including external
            // references. Also prove all cached byte splices are canonical.
            if s.doc.bytes()? != s.raw.as_bytes() || hash(&s.raw) != s.state.current {
                return Err("Cached geometry and recovery diverged. Reopen the map.".into());
            }
            a.write_checked(&s.doc, s.raw.as_bytes(), Some(&s.state.base))?;
            s.state.saved = s.state.current.clone();
            s.state.base = s.state.current.clone();
            notice = "Atlas saved".into();
            if let Err(e) = s.publish(&dir) {
                notice = format!("Atlas saved. Checkpoint pending: {e}")
            }
        }
        Ok(s.view(&s.raw, vec![], notice))
    }
    pub(crate) fn history(&mut self, a: &Atlas<'_>, forward: bool) -> Result<Option<View>, String> {
        self.pending = None;
        let h = &self.s.state;
        let idx = if forward {
            h.cursor
        } else {
            h.cursor.checked_sub(1).ok_or("No undo")?
        };
        let key = h.patches.get(idx).ok_or("No redo")?;
        let Some(mut d) = self.known.get(key).cloned() else {
            return Ok(None);
        };
        let _guard = a.store.begin_write()?;
        let dir = self.checked_dir(a)?;
        let p = segment(&dir, key)?;
        let s = &mut self.s;
        // This exact content-addressed transition was validated in this session.
        step(&mut s.raw, &p, forward)?;
        let c = if forward {
            s.state.current = p.after;
            p.forward
        } else {
            std::mem::swap(&mut d.before, &mut d.after);
            s.state.current = p.before;
            p.reverse
        };
        s.state.cursor = idx + usize::from(forward);
        s.publish(&dir)?;
        self.install(d, c).map(Some)
    }
}
