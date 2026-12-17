use std::{fs, path::Path, process::Command};

use super::*;

fn git(root: &Path, args: &[&str]) -> String {
    let output = Command::new("git")
        .current_dir(root)
        .args([
            "-c",
            "user.email=loreforge-test@example.invalid",
            "-c",
            "user.name=Loreforge Test",
            "-c",
            "commit.gpgsign=false",
            "-c",
            "core.autocrlf=false",
        ])
        .args(args)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{args:?}: {}",
        String::from_utf8_lossy(&output.stderr)
    );
    String::from_utf8(output.stdout)
        .unwrap()
        .trim_end()
        .to_owned()
}

fn edit(root: &Path, content: &str) {
    fs::create_dir_all(root.join("articles")).unwrap();
    fs::write(root.join("articles/vafige.md"), content).unwrap();
}

fn commit(root: &Path, title: &str) {
    git(root, &["add", "--", "articles"]);
    git(root, &["commit", "-m", title]);
}

#[test]
fn validates_remote_identity_without_exposing_credentials() {
    assert_eq!(
        github_repository("git@github.com:Writer/Canon.git").unwrap(),
        "Writer/Canon"
    );
    assert_eq!(
        github_repository("https://github.com/Writer/Canon").unwrap(),
        "Writer/Canon"
    );
    for invalid in [
        "https://github.com/Lein-zu/WIKI-TEST.-.git",
        "https://secret@github.com/Writer/Canon",
        "https://github.com/Writer/Canon.git\nhttps://github.com/Writer/Other",
        "https://github.com.evil.invalid/Writer/Canon",
        "file:///etc",
        "ext::fake",
        "https://github.com/Writer/../Canon",
    ] {
        let error = github_repository(invalid).unwrap_err();
        assert!(!error.contains("secret"));
    }
}

#[test]
fn sync_handles_fast_forward_dirty_tree_divergence_and_history() {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path();
    git(
        root,
        &["init", "--bare", "--initial-branch=main", "remote.git"],
    );
    git(root, &["init", "--initial-branch=main", "writer"]);
    let author = root.join("writer");
    edit(&author, "# Draft one");
    commit(&author, "First revision");
    let first = git(&author, &["rev-parse", "HEAD"]);
    git(&author, &["remote", "add", "origin", "../remote.git"]);
    git(&author, &["push", "origin", "main"]);
    git(root, &["clone", "remote.git", "editor"]);
    let editor = root.join("editor").canonicalize().unwrap();
    let mut app = Git::open(&editor).unwrap();
    app.local_remote = true;
    let target = app.target().unwrap();

    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap()
        .contains("already"));
    edit(&author, "# ChatGPT edit");
    commit(&author, "Remote update");
    git(&author, &["push", "origin", "main"]);

    fs::write(editor.join("untracked.md"), "uncommitted").unwrap();
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap_err()
        .contains("clean"));
    fs::remove_file(editor.join("untracked.md")).unwrap();
    assert!(app
        .sync(Direction::Push, &target)
        .unwrap_err()
        .contains("ahead"));
    assert!(app
        .sync(Direction::Pull, &target)
        .unwrap()
        .contains("fast-forward"));
    assert_eq!(
        fs::read_to_string(editor.join("articles/vafige.md")).unwrap(),
        "# ChatGPT edit"
    );
    let history = app.history("vafige").unwrap();
    assert_eq!(history.len(), 2);
    assert_eq!(history[0].subject, "Remote update");
    assert!(history[0].contains_article);
    assert_eq!(app.revision("vafige", &first).unwrap().body, "# Draft one");

    git(&editor, &["config", "user.name", "Loreforge Test"]);
    git(
        &editor,
        &["config", "user.email", "loreforge-test@example.invalid"],
    );
    git(&editor, &["config", "commit.gpgsign", "false"]);
    edit(&editor, "# Desktop edit");
    fs::write(editor.join("unrelated.md"), "excluded").unwrap();
    git(&editor, &["add", "unrelated.md"]);
    assert!(app
        .commit_articles("Desktop update")
        .unwrap_err()
        .contains("outside"));
    git(&editor, &["restore", "--staged", "unrelated.md"]);
    fs::remove_file(editor.join("unrelated.md")).unwrap();
    app.commit_articles("Desktop update").unwrap();
    assert!(app
        .sync(Direction::Push, &target)
        .unwrap()
        .contains("Pushed"));
    git(&author, &["pull", "--ff-only", "origin", "main"]);
    assert_eq!(
        fs::read_to_string(author.join("articles/vafige.md")).unwrap(),
        "# Desktop edit"
    );

    edit(&editor, "# Local new draft");
    app.commit_articles("Local branch change").unwrap();
    fs::remove_file(author.join("articles/vafige.md")).unwrap();
    commit(&author, "Deleted remotely");
    git(&author, &["push", "origin", "main"]);
    for direction in [Direction::Pull, Direction::Push] {
        assert!(app
            .sync(direction, &target)
            .unwrap_err()
            .contains("diverged"));
    }
    assert_eq!(
        fs::read_to_string(editor.join("articles/vafige.md")).unwrap(),
        "# Local new draft"
    );
    let author_app = Git::open(&author.canonicalize().unwrap()).unwrap();
    assert!(!author_app.history("vafige").unwrap()[0].contains_article);
}

#[test]
fn refuses_mismatched_push_and_fetch_destinations() {
    let sandbox = tempfile::tempdir().unwrap();
    let root = sandbox.path().canonicalize().unwrap();
    git(&root, &["init", "--initial-branch=main"]);
    git(
        &root,
        &["remote", "add", "origin", "https://github.com/Writer/Canon"],
    );
    git(
        &root,
        &[
            "remote",
            "set-url",
            "--push",
            "origin",
            "git@github.com:Writer/Other.git",
        ],
    );
    assert!(Git::open(&root)
        .unwrap()
        .target()
        .unwrap_err()
        .contains("same GitHub repository"));
}
