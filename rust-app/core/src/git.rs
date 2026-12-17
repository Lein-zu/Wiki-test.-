use std::{
    ffi::OsStr,
    path::{Path, PathBuf},
    process::{Command, Output, Stdio},
};

use serde::{Deserialize, Serialize};

use crate::{store::check_id, Article, GitTarget, Revision};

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
        if !root.join(".git").exists() {
            return Ok(None);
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
        let outside_articles = [
            "diff",
            "--cached",
            "--quiet",
            "--",
            ".",
            ":(exclude,glob)articles/*.md",
        ];
        if !self.output(outside_articles)?.status.success() {
            return Err("The Git index has staged changes outside articles/*.md. Finish that commit in Git first.".into());
        }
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
                "Git ignores one or more Markdown articles. Review .gitignore before committing."
                    .into(),
            );
        }
        if self
            .text([
                "status",
                "--porcelain=v1",
                "--untracked-files=all",
                "--",
                ARTICLE_PATHSPEC,
            ])?
            .is_empty()
        {
            return Ok("No article changes to commit.".into());
        }
        self.run(["add", "-A", "--", ARTICLE_PATHSPEC])?;
        self.run([
            "commit",
            "--only",
            "-m",
            message.trim(),
            "--",
            ARTICLE_PATHSPEC,
        ])
        .map_err(|e| {
            format!("{e} Article changes may be staged. Retry after fixing the Git error.")
        })?;
        Ok("Committed article changes locally.".into())
    }

    pub(crate) fn sync(
        &self,
        direction: Direction,
        expected: &GitTarget,
    ) -> Result<String, String> {
        self.verify_target(expected)?;
        self.ensure_clean()?;
        let local = self.head()?;
        let remote_ref = format!("refs/heads/{}", expected.branch);
        self.network(
            "fetch",
            [
                "fetch",
                "--no-tags",
                "--no-recurse-submodules",
                "--no-auto-maintenance",
                "--refmap=",
                "origin",
                &remote_ref,
            ],
        )?;
        let remote = self.text(["rev-parse", "--verify", "FETCH_HEAD^{commit}"])?;
        let remote = remote.trim();
        self.verify_target(expected)?;
        self.ensure_clean()?;
        if self.head()? != local {
            return Err("The local branch moved during fetch. Review it and retry.".into());
        }
        if remote == local {
            return Ok("Local and remote branches are already in sync.".into());
        }
        let local_behind = self.is_ancestor(&local, remote)?;
        let local_ahead = !local_behind && self.is_ancestor(remote, &local)?;
        match (direction, local_behind, local_ahead) {
            (Direction::Pull, true, _) => {
                self.run(["merge", "--ff-only", "--no-overwrite-ignore", "--no-autostash", remote])?;
                Ok("Pulled remote commits by fast-forward.".into())
            }
            (Direction::Pull, false, true) => Ok("Local branch is ahead. Push to publish its commits.".into()),
            (Direction::Push, true, _) => Err("The remote branch is ahead. Pull before pushing.".into()),
            (Direction::Push, false, true) => {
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
        if !matches!(commit.len(), 40 | 64) || !commit.bytes().all(|b| b.is_ascii_hexdigit()) {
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

    fn verify_target(&self, expected: &GitTarget) -> Result<(), String> {
        if self.target()? != *expected {
            return Err(
                "Origin or branch changed. Refresh and confirm the new sync target.".into(),
            );
        }
        Ok(())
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
        for state in [
            "MERGE_HEAD",
            "CHERRY_PICK_HEAD",
            "REVERT_HEAD",
            "rebase-merge",
            "rebase-apply",
            "sequencer",
            "BISECT_START",
        ] {
            let path = self.text(["rev-parse", "--path-format=absolute", "--git-path", state])?;
            if Path::new(path.trim_end_matches(['\n', '\r'])).exists() {
                return Err(
                    "Finish the in-progress Git operation in a terminal before continuing.".into(),
                );
            }
        }
        Ok(())
    }

    fn ensure_clean(&self) -> Result<(), String> {
        self.ensure_idle()?;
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
    ) -> Result<(), String> {
        let output = self.output(args)?;
        if output.status.success() {
            return Ok(());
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

    fn output(&self, args: impl IntoIterator<Item = impl AsRef<OsStr>>) -> Result<Output, String> {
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
            .env("GCM_INTERACTIVE", "Never")
            .args([
                "-c",
                "core.hooksPath=/dev/null",
                "-c",
                "core.fsmonitor=false",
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
        #[cfg(not(test))]
        command.args(["-c", "protocol.file.allow=never"]);
        #[cfg(test)]
        if !self.local_remote {
            command.args(["-c", "protocol.file.allow=never"]);
        }
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            command.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        command
            .args(args)
            .output()
            .map_err(|e| format!("Could not launch Git: {e}"))
    }
}

fn git_error(operation: &str, output: &Output) -> String {
    let stderr = String::from_utf8_lossy(&output.stderr);
    format!(
        "Git {operation} failed ({}): {}",
        output.status,
        stderr.trim()
    )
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
    let path = path.strip_suffix(".git").unwrap_or(path);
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
