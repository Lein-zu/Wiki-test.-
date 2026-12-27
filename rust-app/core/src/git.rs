use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde::{Deserialize, Serialize};

use crate::{store::check_id, Article, GitTarget, Revision};

mod sync;

const ARTICLE_PATHSPEC: &str = ":(glob)articles/*.md";

#[derive(Clone, Copy, Debug, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Direction {
    Pull,
    Push,
}

pub(crate) struct Git {
    executable: PathBuf,
    root: PathBuf,
    #[cfg(test)]
    local_remote: bool,
}

impl Git {
    pub(crate) fn open(root: &Path) -> Result<Self, String> {
        Self::open_optional(root)?.ok_or_else(|| {
            "Local workspace. Select the root of a Git clone to enable history and sync.".into()
        })
    }

    pub(crate) fn open_optional(root: &Path) -> Result<Option<Self>, String> {
        match crate::store::absent_or_metadata(&root.join(".git"))? {
            None => return Ok(None),
            Some(meta) if meta.is_file() || meta.is_dir() => {}
            Some(_) => {
                return Err(
                    "Select a checkout with a regular Git directory or worktree file.".into(),
                )
            }
        }
        let executable = which::which("git")
            .map_err(|_| "Git was not found on the application's PATH.")?
            .canonicalize()
            .map_err(|e| format!("Cannot resolve the Git executable: {e}"))?;
        if executable.starts_with(root) {
            return Err("Git must be installed outside the workspace.".into());
        }
        let git = Self {
            executable,
            root: root.to_path_buf(),
            #[cfg(test)]
            local_remote: false,
        };
        if git.text(["rev-parse", "--is-inside-work-tree"])?.trim() != "true"
            || !git.text(["rev-parse", "--show-prefix"])?.trim().is_empty()
        {
            return Err("Select the Git working tree root.".into());
        }
        Ok(Some(git))
    }

    pub(crate) fn target(&self) -> Result<GitTarget, String> {
        let remotes = self.output(["remote", "get-url", "--all", "origin"])?;
        let pushes = self.output(["remote", "get-url", "--push", "--all", "origin"])?;
        if !remotes.status.success() || !pushes.status.success() {
            return Err(
                "Git sync requires an origin pointing to a separate private GitHub repository."
                    .into(),
            );
        }
        let fetch = self.repository_name(&remotes.stdout)?;
        let push = self.repository_name(&pushes.stdout)?;
        if !fetch.eq_ignore_ascii_case(&push) {
            return Err("Origin must use the same GitHub repository for fetch and push.".into());
        }
        Ok(GitTarget {
            repository: fetch,
            branch: self.branch()?,
        })
    }

    pub(crate) fn commit_articles(&self, message: &str) -> Result<String, String> {
        if message.trim().is_empty() {
            return Err("Enter a commit message.".into());
        }
        self.branch()?;
        self.ensure_idle()?;
        self.ensure_visible_index()?;
        if !self
            .output([
                "diff",
                "--cached",
                "--quiet",
                "--",
                ".",
                ":(exclude,glob)articles/*.md",
                ":(exclude)metadata.loreforge.json",
            ])?
            .status
            .success()
        {
            return Err("The Git index has staged changes outside articles and the metadata registry. Finish that commit in Git first.".into());
        }
        // A staged version may exist only in the index. Never replace it with the worktree.
        if !self
            .output(["diff", "--cached", "--quiet", "--"])?
            .status
            .success()
        {
            return Err(
                "Finish staged article changes in Git before committing from Loreforge.".into(),
            );
        }
        self.ensure_no_ignored_articles()?;
        if !self
            .root
            .join("articles")
            .try_exists()
            .map_err(crate::store::error)?
            && !self
                .run(["ls-files", "-z", "--", ARTICLE_PATHSPEC])?
                .is_empty()
        {
            return Err(
                "The entire articles directory is missing. Review deletions in Git.".into(),
            );
        }
        self.ensure_no_ignored_metadata()?;
        let file = crate::metadata::FILE;
        let tracked_registry = !self.run(["ls-files", "-z", "--", file])?.is_empty();
        let registry_present = self
            .root
            .join(file)
            .try_exists()
            .map_err(crate::store::error)?;
        if tracked_registry && !registry_present {
            return Err("Metadata registry is missing. Review deletion in Git.".into());
        }
        let mut paths = vec![ARTICLE_PATHSPEC];
        // Git commit --only rejects a nonexistent exact pathspec, and some Git
        // versions reject a glob without a match. Include only relevant scopes.
        if registry_present {
            paths.push(file);
        }
        let mut status = vec!["status", "--porcelain=v1", "--untracked-files=all", "--"];
        status.extend(paths.iter().copied());
        if self.text(status)?.is_empty() {
            return Ok("No article or metadata changes to commit.".into());
        }
        for path in &paths {
            if !self
                .run([
                    "ls-files",
                    "--others",
                    "--exclude-standard",
                    "-z",
                    "--",
                    path,
                ])?
                .is_empty()
            {
                self.run(["add", "--intent-to-add", "--", path])?;
            }
        }
        let mut commit = vec!["commit", "--only", "-m", message.trim(), "--"];
        // Include a scope only if it is tracked after intent-to-add.
        for path in paths {
            if !self.run(["ls-files", "-z", "--", path])?.is_empty() {
                commit.push(path);
            }
        }
        self.run(commit).map_err(|e| {
            format!(
                "{e} Review git status before retrying. New paths may have intent-to-add entries."
            )
        })?;
        Ok("Committed article changes locally.".into())
    }

    pub(crate) fn commit_atlas(&self, message: &str) -> Result<String, String> {
        use crate::atlas::storage::ATLAS;

        if message.trim().is_empty() {
            return Err("Enter a commit message.".into());
        }
        self.branch()?;
        self.ensure_idle()?;
        self.ensure_visible_index()?;
        if !self
            .output(["diff", "--cached", "--quiet", "--"])?
            .status
            .success()
        {
            return Err("Finish staged changes in Git before committing the atlas.".into());
        }
        self.ensure_no_ignored_atlas()?;
        if !self
            .root
            .join(ATLAS)
            .try_exists()
            .map_err(crate::store::error)?
            && !self.run(["ls-files", "-z", "--", ATLAS])?.is_empty()
        {
            return Err("The entire atlas directory is missing. Review deletions in Git.".into());
        }
        if self
            .run([
                "status",
                "--porcelain=v1",
                "-z",
                "--untracked-files=all",
                "--",
                ATLAS,
            ])?
            .is_empty()
        {
            return Ok("No atlas changes to commit.".into());
        }
        if !self
            .run([
                "ls-files",
                "--others",
                "--exclude-standard",
                "-z",
                "--",
                ATLAS,
            ])?
            .is_empty()
        {
            self.run(["add", "--intent-to-add", "--", ATLAS])?;
        }
        self.run(["commit", "--only", "-m", message.trim(), "--", ATLAS]).map_err(|e| {
            format!("{e} Review git status before retrying. New paths may have intent-to-add entries.")
        })?;
        Ok("Committed atlas changes locally.".into())
    }

    pub(crate) fn commit_chronology(&self, message: &str) -> Result<String, String> {
        use crate::chronology::storage::FILE;
        if message.trim().is_empty() {
            return Err("Enter a commit message.".into());
        }
        self.branch()?;
        self.ensure_idle()?;
        self.ensure_visible_index()?;
        if !self
            .output(["diff", "--cached", "--quiet", "--"])?
            .status
            .success()
        {
            return Err("Finish staged changes in Git before committing chronology.".into());
        }
        self.ensure_no_ignored_chronology()?;
        if !self
            .root
            .join(FILE)
            .try_exists()
            .map_err(crate::store::error)?
        {
            if self.run(["ls-files", "-z", "--", FILE])?.is_empty() {
                return Ok("No chronology changes to commit.".into());
            }
            return Err("The chronology file is missing. Review its deletion in Git.".into());
        }
        if self
            .run(["status", "--porcelain=v1", "-z", "--", FILE])?
            .is_empty()
        {
            return Ok("No chronology changes to commit.".into());
        }
        self.run(["add", "--intent-to-add", "--", FILE])?;
        self.run(["commit", "--only", "-m", message.trim(), "--", FILE])?;
        Ok("Committed chronology changes locally.".into())
    }

    fn ensure_no_ignored_metadata(&self) -> Result<(), String> {
        if self
            .run([
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
                crate::metadata::FILE,
            ])?
            .is_empty()
        {
            Ok(())
        } else {
            Err("Git ignores the metadata registry. Review ignore rules before continuing.".into())
        }
    }

    fn ensure_no_ignored_chronology(&self) -> Result<(), String> {
        if self
            .run([
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
                crate::chronology::storage::FILE,
            ])?
            .is_empty()
        {
            Ok(())
        } else {
            Err("Git ignores the chronology file. Review ignore rules before continuing.".into())
        }
    }

    fn ensure_no_ignored_atlas(&self) -> Result<(), String> {
        if !self
            .run([
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
                "atlas",
            ])?
            .is_empty()
        {
            return Err("Git ignores atlas files. Review ignore rules before continuing.".into());
        }
        Ok(())
    }

    pub(crate) fn history(&self, id: &str) -> Result<Vec<Revision>, String> {
        check_id(id)?;
        if !self
            .output(["rev-parse", "--verify", "HEAD"])?
            .status
            .success()
        {
            return Ok(Vec::new());
        }
        let path = format!("articles/{id}.md");
        let log = self.run([
            "log",
            "--no-show-signature",
            "--no-notes",
            "-n",
            "100",
            "-z",
            "--format=%H%x00%aI%x00%s",
            "HEAD",
            "--",
            &path,
        ])?;
        let fields: Vec<_> = log
            .strip_suffix(&[0])
            .unwrap_or(&log)
            .split(|byte| *byte == 0)
            .collect();
        if log.is_empty() {
            return Ok(Vec::new());
        }
        let (chunks, remainder) = fields.as_chunks::<3>();
        if !remainder.is_empty() {
            return Err("Git returned an unexpected history format.".into());
        }
        chunks
            .iter()
            .map(|parts| {
                let commit = String::from_utf8_lossy(parts[0]).into_owned();
                if !valid_oid(&commit) {
                    return Err("Git returned an invalid history identifier.".into());
                }
                Ok(Revision {
                    contains_article: self.regular_blob(&commit, &path)?,
                    commit,
                    date: String::from_utf8_lossy(parts[1]).into_owned(),
                    subject: String::from_utf8_lossy(parts[2]).into_owned(),
                })
            })
            .collect()
    }

    pub(crate) fn revision(&self, id: &str, commit: &str) -> Result<Article, String> {
        check_id(id)?;
        if !valid_oid(commit) {
            return Err("Invalid Git revision.".into());
        }
        let path = format!("articles/{id}.md");
        if !self.is_ancestor(commit, "HEAD")? || !self.regular_blob(commit, &path)? {
            return Err(
                "That revision has no regular article in the current branch's history.".into(),
            );
        }
        Ok(Article {
            id: id.into(),
            body: self.text(["cat-file", "blob", &format!("{commit}:{path}")])?,
        })
    }

    fn regular_blob(&self, commit: &str, path: &str) -> Result<bool, String> {
        let entry = self.run(["ls-tree", commit, "--", path])?;
        Ok(entry.starts_with(b"100644 blob ") || entry.starts_with(b"100755 blob "))
    }

    fn branch(&self) -> Result<String, String> {
        let output = self.output(["symbolic-ref", "--quiet", "HEAD"])?;
        if !output.status.success() {
            return Err("Switch to a local branch before using Git operations.".into());
        }
        trimmed(output.stdout)?
            .strip_prefix("refs/heads/")
            .map(str::to_owned)
            .ok_or_else(|| "HEAD must refer to a local branch.".into())
    }

    fn head(&self) -> Result<String, String> {
        trimmed(self.run(["rev-parse", "--verify", "HEAD^{commit}"])?)
    }

    fn ensure_idle(&self) -> Result<(), String> {
        let states = [
            "index.lock",
            "MERGE_HEAD",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
            "rebase-merge",
            "rebase-apply",
            "sequencer",
            "BISECT_START",
        ];
        let args = ["rev-parse", "--path-format=absolute"]
            .into_iter()
            .chain(states.into_iter().flat_map(|name| ["--git-path", name]));
        let paths = self.text(args)?;
        if paths.lines().count() != states.len() {
            return Err("Cannot identify Git operation state paths.".into());
        }
        for path in paths.lines() {
            if Path::new(path).try_exists().map_err(crate::store::error)? {
                return Err(
                    "Finish the in-progress Git operation in a terminal before continuing.".into(),
                );
            }
        }
        Ok(())
    }

    fn ensure_visible_index(&self) -> Result<(), String> {
        // Status omits changes to assume-unchanged and skip-worktree entries.
        let entries = self.run(["ls-files", "-v", "-z"])?;
        if entries
            .split(|b| *b == 0)
            .any(|entry| !entry.is_empty() && !entry.starts_with(b"H "))
        {
            return Err("Git has hidden or unmerged index entries. Resolve conflicts and disable sparse or assume-unchanged paths first.".into());
        }
        Ok(())
    }

    fn ensure_no_ignored_articles(&self) -> Result<(), String> {
        if !self
            .run([
                "ls-files",
                "--others",
                "--ignored",
                "--exclude-standard",
                "-z",
                "--",
                ARTICLE_PATHSPEC,
            ])?
            .is_empty()
        {
            return Err(
                "Git ignores Markdown articles. Review ignore rules before continuing.".into(),
            );
        }
        Ok(())
    }

    fn is_ancestor(&self, old: &str, new: &str) -> Result<bool, String> {
        let output = self.output(["merge-base", "--is-ancestor", old, new])?;
        match output.status.code() {
            Some(0) => Ok(true),
            Some(1) => Ok(false),
            _ => Err(git_error("merge-base", &output)),
        }
    }

    fn repository_name(&self, urls: &[u8]) -> Result<String, String> {
        #[cfg(test)]
        if self.local_remote {
            return trimmed(urls.to_vec());
        }
        github_repository(&trimmed(urls.to_vec())?)
    }

    fn network(
        &self,
        operation: &str,
        args: impl IntoIterator<Item = impl AsRef<OsStr>>,
    ) -> Result<Vec<u8>, String> {
        let output = self.output(args)?;
        if output.status.success() {
            return Ok(output.stdout);
        }
        // Credential helpers and transport errors may echo secrets. Leave those details to Git.
        Err(format!("Git {operation} failed ({}). Check the same-named remote branch, access and credentials in Git, then retry.", output.status))
    }

    fn text(&self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<String, String> {
        String::from_utf8(self.run(args)?).map_err(|_| "Git returned non-UTF-8 data.".into())
    }

    fn run(&self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<Vec<u8>, String> {
        let output = self.output(args)?;
        if output.status.success() {
            Ok(output.stdout)
        } else {
            Err(git_error("command", &output))
        }
    }

    fn protocols(&self) -> &'static str {
        #[cfg(test)]
        if self.local_remote {
            return "file";
        }
        "https:ssh"
    }

    fn command(&self) -> Command {
        let mut command = Command::new(&self.executable);
        command.current_dir(&self.root).stdin(Stdio::null());
        // Do not let inherited repository/config overrides send commands to another checkout.
        for (key, _) in std::env::vars_os() {
            if key
                .to_string_lossy()
                .to_ascii_uppercase()
                .starts_with("GIT_")
            {
                command.env_remove(key);
            }
        }
        command
            .env("GIT_TERMINAL_PROMPT", "0")
            .env("GIT_NO_REPLACE_OBJECTS", "1")
            .env("GIT_ALLOW_PROTOCOL", self.protocols())
            .env("GCM_INTERACTIVE", "Never")
            .env_remove("SSH_ASKPASS")
            .args([
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "core.fsmonitor=false",
                "-c",
                "core.askPass=",
                "-c",
                "credential.interactive=false",
                "-c",
                "fetch.writeCommitGraph=false",
                "-c",
                "core.sshCommand=ssh -o BatchMode=yes -o ConnectTimeout=20",
                "-c",
                "http.lowSpeedLimit=1",
                "-c",
                "http.lowSpeedTime=30",
                "-c",
                "http.followRedirects=false",
                "-c",
                "protocol.ext.allow=never",
                "-c",
                "submodule.recurse=false",
            ]);
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        command
    }

    fn output(&self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<Output, String> {
        self.command()
            .args(args)
            .output()
            .map_err(|e| format!("Could not launch Git: {e}"))
    }
}

fn git_error(operation: &str, output: &Output) -> String {
    // Local filters, config errors and helpers can also include secrets in stderr.
    format!(
        "Git {operation} failed ({}). Check git status and configuration in a terminal.",
        output.status
    )
}

fn valid_oid(oid: &str) -> bool {
    matches!(oid.len(), 40 | 64) && oid.bytes().all(|b| b.is_ascii_hexdigit())
}

fn trimmed(bytes: Vec<u8>) -> Result<String, String> {
    String::from_utf8(bytes)
        .map(|s| s.trim_end_matches(['\n', '\r']).to_owned())
        .map_err(|_| "Git returned non-UTF-8 data.".into())
}

fn github_repository(url: &str) -> Result<String, String> {
    let path = [
        "https://github.com/",
        "ssh://git@github.com/",
        "git@github.com:",
    ]
    .iter()
    .find_map(|prefix| url.strip_prefix(prefix))
    .ok_or("Use a credential-free GitHub HTTPS or GitHub SSH URL for origin.")?;
    let path = if path.to_ascii_lowercase().ends_with(".git") {
        &path[..path.len() - 4]
    } else {
        path
    };
    let valid = |part: &str| {
        !part.is_empty()
            && !matches!(part, "." | "..")
            && part
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    };
    let (owner, repo) = path
        .split_once('/')
        .ok_or("Origin must identify one GitHub repository.")?;
    if !valid(owner) || !valid(repo) {
        return Err("Origin must identify one GitHub repository.".into());
    }
    if path.eq_ignore_ascii_case("Lein-zu/Wiki-test.-") {
        return Err("Use a separate private lore repository for sync.".into());
    }
    Ok(path.into())
}

#[cfg(test)]
mod tests;
