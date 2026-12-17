use super::{trimmed, valid_oid, Direction, Git, GitTarget, ARTICLE_PATHSPEC};
use crate::valid_id;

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
        if !found {
            return Ok(());
        }
        let tree = self.run(["ls-tree", "-z", &format!("{remote}:articles")])?;
        for entry in tree.split(|b| *b == 0).filter(|e| !e.is_empty()) {
            let (header, name) = std::str::from_utf8(entry)
                .map_err(|_| "Non-UTF-8 article path.")?
                .split_once('\t')
                .ok_or("Invalid Git tree entry.")?;
            if !name.to_ascii_lowercase().ends_with(".md") {
                continue;
            }
            if !name.strip_suffix(".md").is_some_and(valid_id)
                || !(header.starts_with("100644 blob ") || header.starts_with("100755 blob "))
            {
                return Err("Incoming Markdown must use regular files and portable article slugs. Review the remote tree in Git.".into());
            }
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
        for path in changes.split(|b| *b == 0).filter(|p| !p.is_empty()) {
            let path = std::str::from_utf8(path).map_err(|_| "Non-UTF-8 article path.")?;
            self.text(["cat-file", "blob", &format!("{remote}:{path}")])
                .map_err(|_| "Cannot read incoming article as UTF-8. Review it in Git.")?;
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
