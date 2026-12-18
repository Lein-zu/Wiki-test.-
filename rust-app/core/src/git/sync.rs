use super::{trimmed, valid_oid, Direction, Git, GitTarget, ARTICLE_PATHSPEC};
use crate::{
    atlas::{
        raster,
        storage::{AtlasTree, ATLAS},
    },
    valid_id,
};

impl Git {
    pub(crate) fn sync(
        &self,
        direction: Direction,
        expected: &GitTarget,
    ) -> Result<String, String> {
        self.verify_target(expected)?;
        self.ensure_clean()?;
        let local = self.head()?;
        let remote_ref = format!("refs/heads/{}", expected.branch);
        let fetched = self.fetch_tip(&remote_ref)?;
        let remote = fetched.as_str();
        self.verify_snapshot(expected, &local)?;
        if remote == local {
            return Ok("Local and remote branches are already in sync.".into());
        }
        let local_behind = self.is_ancestor(&local, remote)?;
        let local_ahead = !local_behind && self.is_ancestor(remote, &local)?;
        match (direction, local_behind, local_ahead) {
            (Direction::Pull, true, _) => {
                self.validate_incoming(&local, remote)?;
                self.verify_snapshot(expected, &local)?;
                self.run(["merge", "--ff-only", "--no-overwrite-ignore", "--no-autostash", remote])?;
                Ok("Pulled remote commits by fast-forward.".into())
            }
            (Direction::Pull, false, true) => Ok("Local branch is ahead. Push to publish its commits.".into()),
            (Direction::Push, true, _) => Err("The remote branch is ahead. Pull before pushing.".into()),
            (Direction::Push, false, true) => {
                self.validate_incoming(remote,&local)?;
                self.verify_snapshot(expected, &local)?;
                let refspec = format!("{local}:{remote_ref}");
                self.network(
                    "push",
                    ["push", "--no-follow-tags", "--recurse-submodules=no", "origin", &refspec],
                )?;
                Ok("Pushed local commits.".into())
            }
            _ => Err("The branches diverged. Resolve and commit the merge in Git, then retry. Loreforge did not merge, reset or push.".into()),
        }
    }

    fn verify_snapshot(&self, expected: &GitTarget, local: &str) -> Result<(), String> {
        self.ensure_clean()?;
        self.verify_target(expected)?;
        if self.head()? != local {
            return Err("The local branch moved during sync. Review it and retry.".into());
        }
        Ok(())
    }

    fn fetch_tip(&self, branch: &str) -> Result<String, String> {
        // Pin the advertised object. FETCH_HEAD belongs to every Git client on this checkout.
        let advertised = self.network(
            "ls-remote",
            ["ls-remote", "--exit-code", "--refs", "origin", branch],
        )?;
        let line = trimmed(advertised)?;
        let (oid, name) = line
            .split_once('\t')
            .ok_or("Unexpected Git branch response.")?;
        if name != branch || !valid_oid(oid) {
            return Err("Could not identify one exact remote branch.".into());
        }
        self.network(
            "fetch",
            [
                "fetch",
                "--no-write-fetch-head",
                "--no-prune",
                "--no-prune-tags",
                "--no-tags",
                "--no-recurse-submodules",
                "--no-auto-maintenance",
                "--refmap=",
                "origin",
                oid,
            ],
        )?;
        Ok(oid.to_owned())
    }

    pub(super) fn validate_incoming(&self, local: &str, remote: &str) -> Result<(), String> {
        self.validate_atlas(local, remote)?;
        self.validate_chronology(local, remote)?;
        self.validate_metadata(local, remote)?;
        // Inspect the prospective tree before a checkout can materialize links or bad articles.
        let root = self.run(["ls-tree", "-z", remote])?;
        let mut found = false;
        for entry in root.split(|b| *b == 0) {
            let Some(name) = entry.splitn(2, |b| *b == b'\t').nth(1) else {
                continue;
            };
            if name.eq_ignore_ascii_case(b"articles") {
                if name != b"articles" || !entry.starts_with(b"040000 tree ") {
                    return Err("Expected a regular lowercase articles directory.".into());
                }
                found = true;
            }
        }
        let tree = if found {
            self.run(["ls-tree", "-z", &format!("{remote}:articles")])?
        } else {
            Vec::new()
        };
        let mut has_articles = false;
        for entry in tree.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let (header, name) = std::str::from_utf8(entry)
                .map_err(|_| "Non-UTF-8 article path.")?
                .split_once('\t')
                .ok_or("Invalid Git tree entry.")?;
            if !name.to_ascii_lowercase().ends_with(".md") {
                continue;
            }
            has_articles = true;
            if !name.strip_suffix(".md").is_some_and(valid_id)
                || !(header.starts_with("100644 blob ") || header.starts_with("100755 blob "))
            {
                return Err("Incoming Markdown must use regular files and portable article slugs. Review the remote tree in Git.".into());
            }
        }
        if !has_articles
            && self
                .run([
                    "ls-tree",
                    "-r",
                    "-z",
                    "--name-only",
                    local,
                    "--",
                    "articles",
                ])?
                .split(|c| *c == 0)
                .any(|path| path.ends_with(b".md"))
        {
            return Err(
                "Sync would remove all Markdown articles. Review this deletion in Git.".into(),
            );
        }
        let changes = self.run([
            "diff",
            "--no-ext-diff",
            "--no-renames",
            "--name-only",
            "--diff-filter=AMT",
            "-z",
            local,
            remote,
            "--",
            ARTICLE_PATHSPEC,
        ])?;
        let mut incoming = std::collections::BTreeSet::new();
        for path in changes.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            let path = std::str::from_utf8(path).map_err(|_| "Non-UTF-8 article path.")?;
            let body = self
                .text(["cat-file", "blob", &format!("{remote}:{path}")])
                .map_err(|_| "Cannot read incoming article as UTF-8. Review it in Git.")?;
            crate::metadata::read(&body).map_err(|e| format!("Invalid metadata in {path}: {e}"))?;
            let mut markers = crate::atlas::article_ids(&body);
            if let Some(id) = markers.next() {
                if markers.next().is_some() || !incoming.insert(id.to_owned()) {
                    return Err(format!("Duplicate article identities in {path}."));
                }
            }
        }
        // A move transfers the old marker to an added/modified blob. Reject
        // removals and replacements without a destination before checkout.
        let prior = self.run([
            "diff",
            "--no-ext-diff",
            "--no-renames",
            "--name-only",
            "--diff-filter=DMT",
            "-z",
            local,
            remote,
            "--",
            ARTICLE_PATHSPEC,
        ])?;
        for path in prior.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            let path = std::str::from_utf8(path).map_err(|_| "Non-UTF-8 article path.")?;
            let old = self.text(["cat-file", "blob", &format!("{local}:{path}")])?;
            for marker in crate::atlas::article_ids(&old) {
                if !incoming.remove(marker) {
                    return Err(format!("Sync would drop the stable article ID from {path}. Review the deletion in Git."));
                }
            }
        }
        if !incoming.is_empty() {
            // Only genuinely new claims can collide with an unchanged article.
            // Git narrows candidates. The Markdown parser excludes code samples.
            let candidates = self.output([
                "grep",
                "--no-textconv",
                "-a",
                "-F",
                "-l",
                "-z",
                "-e",
                "<!-- loreforge-id: ",
                local,
                "--",
                ARTICLE_PATHSPEC,
            ])?;
            match candidates.status.code() {
                Some(1) => return Ok(()),
                Some(0) => (),
                _ => return Err("Could not check existing article identities in Git.".into()),
            }
            for path in candidates
                .stdout
                .split(|b| *b == 0)
                .filter(|p| !p.is_empty())
            {
                let spec = std::str::from_utf8(path).map_err(|_| "Non-UTF-8 article path.")?;
                let body = self.text(["cat-file", "blob", spec])?;
                if crate::atlas::article_ids(&body).any(|id| incoming.contains(id)) {
                    return Err("Sync would duplicate an existing article identity. Review the copied marker in Git.".into());
                }
            }
        }
        Ok(())
    }

    fn validate_metadata(&self, old: &str, target: &str) -> Result<(), String> {
        use crate::metadata::{Registry, FILE, MAX_BYTES};
        let listing = self.run(["ls-tree", "-l", "-z", target])?;
        let mut present = false;
        for entry in listing.split(|b| *b == 0) {
            let Some(tab) = entry.iter().position(|&b| b == b'\t') else {
                continue;
            };
            let (header, name) = (&entry[..tab], &entry[tab + 1..]);
            if !name.eq_ignore_ascii_case(FILE.as_bytes()) {
                continue;
            }
            let fields = std::str::from_utf8(header)
                .map_err(|_| "Invalid metadata tree entry.")?
                .split_ascii_whitespace()
                .collect::<Vec<_>>();
            match fields.as_slice() {
                ["100644", "blob", oid, size]
                    if name == FILE.as_bytes()
                        && valid_oid(oid)
                        && size.parse::<usize>().is_ok_and(|n| n <= MAX_BYTES) =>
                {
                    present = true;
                    Registry::parse(&self.text(["cat-file", "blob", oid])?)?;
                }
                _ => {
                    return Err(
                        "Metadata registry must be a regular lowercase file within 4 MiB.".into(),
                    )
                }
            }
        }
        if !present && !self.run(["ls-tree", "-z", old, "--", FILE])?.is_empty() {
            return Err("This would delete the metadata registry. Review it in Git.".into());
        }
        Ok(())
    }

    fn validate_chronology(&self, old: &str, target: &str) -> Result<(), String> {
        use crate::chronology::storage::{parse, FILE, MAX_BYTES};
        let listing = self.run(["ls-tree", "-l", "-z", target])?;
        let mut present = false;
        for entry in listing.split(|b| *b == 0) {
            let Some(tab) = entry.iter().position(|&b| b == b'\t') else {
                continue;
            };
            let (header, name) = (&entry[..tab], &entry[tab + 1..]);
            if !name.eq_ignore_ascii_case(FILE.as_bytes()) {
                continue;
            }
            let meta = std::str::from_utf8(header).map_err(|_| "Invalid Git chronology entry.")?;
            let fields = meta.split_ascii_whitespace().collect::<Vec<_>>();
            match fields.as_slice() {
                ["100644", "blob", oid, size]
                    if name == FILE.as_bytes()
                        && valid_oid(oid)
                        && size.parse::<usize>().is_ok_and(|n| n <= MAX_BYTES) =>
                {
                    present = true;
                    parse(&self.run(["cat-file", "blob", oid])?)
                        .map_err(|e| format!("Git chronology validation failed: {e}"))?;
                }
                _ => {
                    return Err(
                        "Git chronology must be a lowercase regular file within 16 MiB.".into(),
                    )
                }
            }
        }
        if !present && !self.run(["ls-tree", "-z", old, "--", FILE])?.is_empty() {
            return Err("This would delete the chronology. Review it in Git.".into());
        }
        Ok(())
    }

    fn validate_atlas(&self, old: &str, target: &str) -> Result<(), String> {
        use std::collections::BTreeSet;

        let root = self.run(["ls-tree", "-z", target])?;
        let mut present = false;
        for entry in root.split(|b| *b == 0) {
            if let Some(name) = entry.splitn(2, |b| *b == b'\t').nth(1) {
                if name.eq_ignore_ascii_case(ATLAS.as_bytes()) {
                    if name != ATLAS.as_bytes() || !entry.starts_with(b"040000 tree ") {
                        return Err("Expected a regular lowercase atlas directory.".into());
                    }
                    present = true;
                }
            }
        }
        if !present {
            if !self.run(["ls-tree", "-z", old, "--", ATLAS])?.is_empty() {
                return Err(
                    "Sync would remove the entire Atlas. Review this deletion in Git.".into(),
                );
            }
            return Ok(());
        }
        let listing = self.run(["ls-tree", "-r", "-t", "-l", "-z", target, "--", ATLAS])?;
        let changes = self.run([
            "diff",
            "--no-ext-diff",
            "--no-renames",
            "--name-only",
            "-z",
            old,
            target,
            "--",
            ATLAS,
        ])?;
        let changes: BTreeSet<_> = changes.split(|b| *b == 0).collect();
        let manifests: BTreeSet<_> = changes
            .iter()
            .filter_map(|p| p.strip_suffix(b"/raster.json"))
            .collect();
        let mut tree = AtlasTree::default();
        for entry in listing.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let (header, path) = std::str::from_utf8(entry)
                .map_err(|_| "Non-UTF-8 atlas path.")?
                .split_once('\t')
                .ok_or("Invalid atlas tree entry.")?;
            let parts = header.split_ascii_whitespace().collect::<Vec<_>>();
            match parts.as_slice() {
                ["040000", "tree", _, "-"] => tree.directory(path)?,
                ["100644", "blob", oid, size] if valid_oid(oid) => {
                    let size = size.parse().map_err(|_| "Invalid atlas blob size.")?;
                    tree.file(path, size, |_| self.run(["cat-file", "blob", oid]))?;
                }
                _ => {
                    return Err(
                        "Atlas tree contains a link, executable or unsupported Git object.".into(),
                    )
                }
            }
        }
        let mut tiles = Vec::new();
        tree.finish(|path, w, h| {
            let asset = path.rsplitn(3, '/').nth(2).unwrap_or_default();
            if changes.contains(path.as_bytes()) || manifests.contains(asset.as_bytes()) {
                tiles.push((path.to_owned(), w, h));
            }
            Ok(())
        })?;
        self.validate_tiles(target, &tiles)
    }

    fn validate_tiles(&self, target: &str, tiles: &[(String, u32, u32)]) -> Result<(), String> {
        use std::{
            io::{BufRead, BufReader, Read, Write},
            process::Stdio,
        };

        if tiles.is_empty() {
            return Ok(());
        }
        // A single subprocess, with one bounded response in flight, avoids launching
        // thousands of processes or accumulating whole raster blobs in memory.
        let mut child = self
            .command()
            .args(["cat-file", "--batch"])
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::null())
            .spawn()
            .map_err(|_| "Could not start Git atlas blob validation.")?;
        let mut stdin = child.stdin.take().expect("piped Git input");
        let mut stdout = BufReader::new(child.stdout.take().expect("piped Git output"));
        let result: Result<(), String> = (|| {
            let mut header = String::new();
            let mut bytes = Vec::new();
            for (path, w, h) in tiles {
                writeln!(stdin, "{target}:{path}")
                    .map_err(|_| "Cannot request a Git atlas tile.")?;
                header.clear();
                stdout
                    .read_line(&mut header)
                    .map_err(|_| "Cannot read Git atlas response.")?;
                let parts = header.split_ascii_whitespace().collect::<Vec<_>>();
                let [oid, "blob", size] = parts.as_slice() else {
                    return Err("Git returned an invalid atlas blob header.".into());
                };
                let size = size
                    .parse::<usize>()
                    .ok()
                    .filter(|n| *n <= raster::MAX_TILE_BYTES)
                    .filter(|_| valid_oid(oid))
                    .ok_or("Git returned an oversized or invalid atlas tile.")?;
                bytes.resize(size, 0);
                stdout
                    .read_exact(&mut bytes)
                    .map_err(|_| "Git atlas blob ended early.")?;
                let mut separator = [0];
                stdout
                    .read_exact(&mut separator)
                    .map_err(|_| "Missing Git atlas blob delimiter.")?;
                if separator != *b"\n" {
                    return Err("Invalid Git atlas blob delimiter.".into());
                }
                raster::validate_tile(&bytes, *w, *h)
                    .map_err(|e| format!("Invalid atlas tile {path}: {e}"))?;
            }
            Ok(())
        })();
        drop(stdin);
        drop(stdout);
        let waited = child
            .wait()
            .map_err(|_| "Could not wait for Git atlas blob validation.")?;
        result?;
        if !waited.success() {
            return Err("Git atlas blob validation did not finish.".into());
        }
        Ok(())
    }

    fn verify_target(&self, expected: &GitTarget) -> Result<(), String> {
        if self.target()? != *expected {
            return Err(
                "Origin or branch changed. Refresh and confirm the new sync target.".into(),
            );
        }
        Ok(())
    }

    pub(super) fn ensure_clean(&self) -> Result<(), String> {
        self.ensure_idle()?;
        self.ensure_visible_index()?;
        self.ensure_no_ignored_articles()?;
        self.ensure_no_ignored_atlas()?;
        self.ensure_no_ignored_chronology()?;
        self.ensure_no_ignored_metadata()?;
        let status = self.run([
            "status",
            "--porcelain=v1",
            "-z",
            "--untracked-files=all",
            "--ignore-submodules=none",
        ])?;
        if !status.is_empty() {
            return Err(
                "Git sync requires a clean working tree. Commit or move local changes first."
                    .into(),
            );
        }
        Ok(())
    }
}
